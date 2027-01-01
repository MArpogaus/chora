# Configuration

Views are YAML files in git, and an agent can read and write them. A strict
schema validates each file. It rejects unknown keys and catches the YAML
traps, for example `no` read as `false`.

The core reads no configuration file. It runs one startup command (D30), for
example `chora-flavor`, which starts the systemd target of a flavor:

```bash
chora -- chora-flavor tiling
```

## Locations

```text
~/.config/chora/
├── views/              # one file per view
├── flavors/            # bundles of views, plugins and services
├── plugins/            # plugin manifests
├── shaders/            # GLSL ES shaders
├── clients.yaml        # the names and capabilities of `clients up`
├── settings.yaml       # the settings of the system, for every look
├── chora-tiling.yaml   # the options and bindings of chora-tiling
├── chora-notify.yaml   # the options of chora-notify
└── chora-assistant.yaml # the options of chora-assistant
```

The directory is a git repository. It contains no secrets. The package
installs the reference flavors to `/usr/share/chora/`.

Fonts are not there: the core draws text with the system fonts and with
every directory listed in `CHORA_FONT_DIRS`, separated by `:`. A user
font in `~/.local/share/fonts` needs no setting at all.

## System settings

`chora/settings.yaml` holds what is the same in every look (backlog N2).
Its settings:

| Setting | Values | Effect |
|---------|--------|--------|
| `appearance.dark` | `true`, `false`, `null` (default) | dark mode: `true` shows the dark variant of every look and `false` the light one, at once; `null` leaves each look to its default, see below |
| `appearance.text_size` | `100`, `125`, `150`, `null` (default, as `100`) | the size of the text in percent of the own size of each look, at once: the sheets, the bar, the launcher and the title bars of xp grow with it. What has no room on a small screen takes the largest size that fits. So on a small screen the list of all keys grows only as far as all its rows fit. A foot that a look starts has its letters in that size: the font that the look, or else `foot.ini`, names, times the percent. A terminal that is open keeps its size, and another terminal than foot has its own. GTK programs have a size of their own too: `gsettings set org.gnome.desktop.interface text-scaling-factor 1.25`, for every desktop of the account |
| `clock.hours` | `12`, `24`, `null` (default) | the clocks of every look read `3:05 PM` or `15:05`, at once; `null` leaves each look to its own format: xp 12 hours, the others 24 |
| `display.scales` | the scale of a screen in percent, from 10 to 1000, by its name; `{}` (default) | each look gives a screen its scale at the start and when its cable comes back; a screen without one keeps the scale that it has. A kanshi profile that names a scale sets it too, so use one of the two |
| `effects.motion` | `true`, `false`, `null` (default) | `false`: no window wobbles, pours into its button, glides to its place or fades, and no text of mc writes itself; `true` and `null` leave each look its own `effects` |
| `programs.terminal` | a command, `null` (default) | the terminal that every look starts, such as `kitty`; `null` leaves each look its own (foot with the colours and the margins of the look), which also stays when the command is only its program. The command goes before the `-e` (or what the terminal takes instead) of a program that needs a terminal |

```yaml
# ~/.config/chora/settings.yaml
appearance:
  dark: true
clock:
  hours: 24
display:
  scales:
    eDP-1: 150
```

`choractl set appearance.dark true` is the one door of a change: it
checks the value by the schema, saves the file and emits
`setting.changed` ([API](api.md#events)). Each look then reads the file
again and switches, and it reads the file at its start, so the value
survives a restart. The values are in the settings that every look has
(`Common` of the kit), which a look fills from the `settings.yaml` in the
folder of its own file; no
look has a `theme` key of its own, and a `theme` in the file of a look
is ignored ([Keys that moved](#keys-that-moved)). The voice agent
changes it with the MCP tool `set_setting` after the person confirmed
it ([Voice](voice.md)). `choractl get [KEY]` prints the settings. A
value that is no JSON is a string, and `null` unsets a setting. An edit
by hand applies at the next start of a look or the next change. A file
that does not parse takes the defaults and `choractl set` refuses until
it is fixed, as for the settings of a plugin.

How each look shows dark mode:

| Look | `true` | `false` |
|------|--------|---------|
| construct | the dark sky, floor and glass | the light ones |
| tiling | the palette Ink | Paper |
| mc | the dark colors | the light colors |
| xp | Luna, unchanged; the helper balloon is dark | Luna |

Unset, construct is light and mc dark; tiling asks the desktop (the
settings portal, else `gsettings`) and takes Ink when it says nothing.
XP had no dark theme, so the xp look keeps Luna: the taskbar, Start menu
and windows do not change. Only the shared helper (the balloon of the
assistant and its question card) takes a flat dark palette. In xp the
setting is the check box "Use dark mode for the helper and the apps" under
Start, Control Panel, Display, Appearance, Effects.

### The settings on the screen

`Super+comma` shows the settings of every look in tiling, in mc and in the
construct: the look (light or dark), the sound, the clock (24 or 12 hours),
the motion of the windows, the terminal, one of the installed programs that
chora knows (`chora_kit::terminal`), and whether the voice agent hears the
microphone, as its method `mute` says ([The mic](hud.md#the-mic)). The rows are the same (`chora_kit::rows`), each
look draws them in its own style: tiling on a card, the construct on a glass
card, mc in its margin column. `Up` and `Down` choose a row, `Left` and
`Right` change it, `Enter` takes the other word or the next program or
mutes, `Esc` or the same
key closes them; the pointer takes a word or a place on the track of the
volume, and in tiling and the construct the button Mute beside it. A change is saved
in `settings.yaml` and every look follows at once; one that cannot be saved,
for example on a full disk, does not apply, and a notice says why;
the microphone is not in that file, which a helper can change.

xp keeps the dialogs of XP: there `Super+comma` opens the Control Panel, and
closes it. Display, Appearance, Effects has the check
boxes for the motion of the windows and for dark mode, Sounds and Audio
Devices has the volume and, under Voice, whether the helper listens to the
microphone, and Set Program Access and Defaults the terminal. XP
has no choice of 12 or 24 hours in Date and
Time, so xp has none yet; its clock follows `clock.hours`.

## Views

A view is a part of the scene and the plugins that drive it (D35):

<!-- parses: view -->
```yaml
# ~/.config/chora/views/work.yaml
name: work
plugins:
- name: tiling
  config: {layout: fair, gap: 12}
scene:
- id: work-corner
  kind: group
  props:
    transform: {translate: [1800, 20]}
- id: work-badge
  kind: rect
  parent: work-corner
  props:
    size: [100, 30]
    color: [0.2, 0.5, 1.0, 1.0]
input:
  keyboard: {repeat_rate: 30, repeat_delay: 250}
  touchpad: {tap: true, natural_scroll: true}
  mouse: {accel_profile: flat, accel_speed: -0.2}
```

- `choractl view load work` first sends `input` to the core method
  `input.configure`, if the view has it. Then it starts each plugin of
  the view that does not run yet, with the `exec` of its manifest. It
  waits up to 10 s until the plugin connects. It passes each `config` to
  the method that the manifest names in `configure`. Then it applies the
  nodes of the view as one transaction.
  It prints the started plugins, the count of nodes and, as `input`, the
  answer of `input.configure`.
- The client `view-work` owns the nodes. A second load replaces them,
  `choractl view unload work` removes them.
- `choractl view save work` writes the nodes of `view-work` as they are
  now to `~/.config/chora/views/work.yaml`, or to `--file PATH`. It keeps
  the plugins and the `input` of the file that was there, not the live
  settings of the core. If that file does not parse, or if it has a
  scene and the view is not loaded and so owns no nodes, the save fails
  and the file stays as it is. A plugin or an
  agent changes the nodes as `view-work`, for example
  `choractl --name view-work apply`.
- A node has an `id`, a `kind` (`group`, `rect`, `image`, `shader` or
  `text`), a `parent`
  (the root by default) and its `props` as in a `create` command.
- A name has lowercase letters, digits, `_`, `-` and `.`, and starts
  with a letter, so that its file stays in its directory. A name does
  not end in `.yaml`, because such a name is a path. The file
  `NAME.yaml` must name the same view.
- The view `login`, `~/.config/chora/views/login.yaml`, loads by itself at
  each login, before the look starts. The touchpad and the key repeat have
  no other setting, and the core forgets them when it ends. A file with
  `name: login` and an `input` like the one above is enough. An error is in
  the journal of the session: `journalctl --user -u 'chora@*'`, under uwsm
  `journalctl --user -u wayland-wm@chora.service`.
- `choractl view load` also takes the path of a YAML file; the MCP tools
  take names only. From the MCP tools, `input`, plugin starts and
  `config` need grants of `view-NAME` (see
  [Plugins](api.md#plugins)).
- `input` sets the input devices of the whole session through
  `input.configure`, so the core reads no file for them (D35).
  `keyboard` has `repeat_rate` and `repeat_delay`. `touchpad` and
  `mouse` have `tap`, `natural_scroll`, `left_handed`, `accel_profile`
  and `accel_speed`. [IPC methods](api.md#ipc-methods) gives the ranges
  and the rules.
- A plugin that a view starts gets no stdin and no stdout of `choractl`,
  which carry MCP under `choractl mcp`.

`choractl` looks for `NAME.yaml` in `$XDG_CONFIG_HOME/chora/views/` first
(`~/.config/chora/views/` by default), and then in
`/usr/share/chora/views/`. An empty or relative `$XDG_CONFIG_HOME` or
`$HOME` does not count, so no view or manifest comes from the current
directory by accident.

### Strict YAML

`choractl` reads views and manifests with `serde-saphyr` (D41). Unknown
keys, duplicate keys and unknown tags are errors. Only `true` and `false`
are booleans, so `no` stays the string `no`.

### A broken settings file

The plugins `chora-tiling`, `chora-xp`, `chora-notify`,
`chora-assistant`, `chora-mc` and `chora-construct` and the service
`chora-voice` read their settings file (D62) as strict YAML too. If the file does not parse or check, the plugin does not stop. It starts with its
default settings, writes the error to its log and does not change the
file. The four looks also show a notice with the file, the line and the key,
which stays until you click it.
`chora-voice` does not start on a broken file. It writes the error to
its log. The error names the kind of the wrong value or the line of the
wrong YAML. It does not quote the value or the line, because a value at
a wrong place may be a secret.

While the file is broken, `settings.set` and each other save of the
settings fail with an error that names the file. Thus no save writes the
defaults over your edits. Correct the file and call `settings.reload`.
When the reload succeeds, the plugin applies the file and saves again. A
`settings.reload` of a broken file keeps the running settings, returns
the error and also stops the saves until the file is correct.

A save also fails for a file that you made read-only: the file stays, and
a notice says it when you made the change on the screen. It also fails while the file has an edit that no `settings.reload`
took, or one that the plugin could not apply. The change of the save
applies, and the file keeps your edit. `chora-xp` shows a notice then. Call `settings.reload` to take the
file as it is. Then make the change again, because it was not saved.

A key name that the core does not know, such as `Super+Enter` for
`Super+Return`, does not break the file. The plugin starts without this
binding and writes its name to the log. A change that brings another such
key later fails.

### Keys that moved

A look reads past the few keys that an earlier version had, and applies
the rest of the file. A notice names each with its new place, once for each
version. The value does not move by itself. The old key stays in the file, also
when the look saves, until you take it out.

| Key | Now |
|-----|-----|
| `theme` of `chora-mc` and `chora-construct`, `look.theme` of `chora-tiling` | `appearance.dark` in `settings.yaml`, for every look |
| `keys` of `chora-construct` | `bindings`; the keys of the old list do not apply |
| `assistant` of `chora-xp` | `enabled` in `chora-assistant.yaml` |
| `effects.cube` of `chora-xp` | none; xp has no cube of its own |
| `voice_hud: true`, `false` or `own` | none; `enabled` in `chora-assistant.yaml` turns the helper off |

A key with a typing error still breaks the file. An empty file, or one with
only comments, has the default settings.

### An old list of keys

A `bindings` in the settings file of a look replaces the whole list of the
look. A file from an earlier version thus hides the keys that came later.
The look then shows a notice with the file and the missing keys, once for each
file and version. Add the keys that you want, or take `bindings` out of the
file. To change one key, let the look write the list:
`choractl call tiling settings.set '{"bindings": {"MOD+x": "close"}}'`.

A `confirm` list in `chora-voice.yaml` replaces the default list in the same way
([Voice](voice.md)). The agent then does without a question what your list leaves
out. A notice names the missing questions, once for each version and file.

### Plugin manifests

A manifest tells `choractl` how to start and how to configure a plugin. It
lives in `plugins/NAME.yaml` of the same directories:

<!-- parses: manifest -->
```yaml
# /usr/share/chora/plugins/tiling.yaml
name: tiling
exec: chora-tiling
configure: set_layout
description: Tiles the windows with the tags and layouts of awesome.
```

| Key | Meaning |
|-----|---------|
| `name` | the client name of the plugin |
| `exec` | the shell command that starts it |
| `configure` | the exported method that takes the `config` of a view; a view without `config` needs none |
| `description` | what the plugin does |

The package installs the manifest of `chora-tiling`.

### Clients file

`choractl clients up [FILE]` applies a file that maps client names to
their grants (see [API](api.md#client-sockets)):

<!-- parses: clients -->
```yaml
# ~/.config/chora/clients.yaml
agent:
  grants: [screen.capture]
showroom:
  grants: []
```

The grants are the seven capabilities of `choractl grant` (see
[API](api.md#client-sockets)). An agent that
drives the window manager needs `methods.call`, and one that starts apps
needs `activation.token`. Both let it take the keyboard focus. A name
that may end chora needs `session.quit`. A name that may change the
settings of a plugin, or call a plugin method that starts programs, such
as `app.open` of `chora-mc`, also needs `methods.privileged`. So does
a name that sets the input devices with `input.configure`.

The names follow the rules of `hello`. `clients up` opens the socket of
every name with exactly the capabilities of its list. A socket that
already has the equal capabilities stays with its connections and gets
them back after the revoke binding. Changed capabilities recreate the
socket and disconnect its Wayland clients. A name with a client socket
takes no `choractl grant` and no `choractl revoke`; the file decides.
While a name is connected or in its grace time, its socket cannot open.
`clients up` then only syncs the grants of the name, says on stderr that the
socket stays closed, and goes on with the other names. Without `FILE` it reads
`$XDG_CONFIG_HOME/chora/clients.yaml`, else `~/.config/chora/clients.yaml`;
`-` is stdin.

### Injected keys

The window managers chora-tiling, chora-xp, chora-mc and chora-construct
ignore a key that `input.inject` sent (`injected` is true in
`input.key`), for every binding. A client with the inject grant cannot
press a binding for the user, so automation calls the methods of the
window manager instead, such as `window.give`. The same setting covers
every key and pointer press, drag and release of `input.inject` that
would act for the person. In tiling and xp that is every `node.key`,
`pointer.pressed`, `pointer.moved` and `pointer.released`, so an
injected click focuses no window and starts no program and the Menu key
opens no menu. In the construct it is the keys of the walk (the walk
keys, the terminal, close, windows and cube keys, and `Return` to fly
into a window), the keys of the window list and the help, and a press on
the space, on a pane, on a row of the list or on a cube face. In mc it
is a press on a hit, an agent column, a line of the overview or a
window, and the keys that turn the page and go back. A notification card
takes no injected press either. The pointer events that are no press
carry the flag as well: an injected `Super` and click (`input.button`
and `input.moved`) drags no window, turns no cube and moves no pane; an
injected pointer move (`pointer.entered`) focuses no window with
`focus: follow_mouse` and marks no hover; an injected scroll
(`pointer.scroll`) walks no camera, resizes no pane and scrolls no
page. In the assistant an injected press on the row that opens the chat,
on Close, on a helper row or on the figure does nothing. The setting
`test_accept_injected_keys` of each of the four is `false`, and it is for
tests only: `tests/headless-session.sh` and the persona session turn it
on through the environment variable `CHORA_TEST_ACCEPT_INJECTED_KEYS=1`
so that tests and personas can drive the bindings. Production keeps it
off.

## chora-tiling

`chora-tiling` connects with the client name `tiling`. Grants and
`choractl restart` use this name.

| Flag | Meaning |
|------|---------|
| `--config FILE` | the settings file instead of `$XDG_CONFIG_HOME/chora/chora-tiling.yaml` |
| `--print-config` | prints the default settings and exits |
| `--output NAME` | manages only this output; can come more than once (see below) |
| `--ignore APP_ID` | leaves the windows with this app id to other clients; can come more than once |

`chora-tiling` reads `chora/chora-tiling.yaml` in `$XDG_CONFIG_HOME`, by
default `~/.config`, or the file of `--config`. Without a file, it uses its
default, which `chora-tiling --print-config` prints. The file holds the
settings of D62: `settings.set` changes them at once and writes the file
again, without its comments (see [API](api.md#plugin-methods)). The
plugin writes only the settings that differ from the defaults. Edits by
hand apply with `settings.reload` or `MOD+Ctrl+r`, or at the next start
of the plugin. The
default file lists every option. A file can leave options out, and they
take their defaults; a map such as `bindings` in the file replaces the
default map:

| Option | Meaning |
|--------|---------|
| `modifier` | what `MOD` means in the bindings: Super or Alt |
| `gap` | the gap of the old look, in logical pixels: the edge gets it, two tiles get twice; it applies where `look` has `null` for a gap, and `set_layout` sets it, which also sets both gaps of `look` to `null` |
| `look` | the look of the windows, in logical pixels: `gap_outer` (12) between the border of a tile and the edge of the work area, `gap_inner` (12) between the borders of two tiles (both measured from the outer edge of the border, so a window starts `border` further in), `radius` (10) of the corners, `border` (2) the width of the border outside each window, `animations` (true) whether changes move over time, `shadows` (true) and `palette`, colours that replace those of the theme (`base`, `surface`, `surface_2`, `line`, `text`, `muted`, `accent`, `on_accent`, `accent_2`, `urgent`, each `#rrggbb`); `gap_outer` takes `gap` when `null` and `gap_inner` takes twice `gap`, so the effective gaps are 12 and 12 with the default file and `2 * gap` between tiles when both are `null` (an odd inner gap is exact: the extra pixel goes to one side of each tile); the max and fullscreen layouts, and a maximized window, have no gap, no border and square corners; `settings.set` checks the values |
| `tags` | the number of tags of each output, at most 16 |
| `layouts` | the layouts in the order of `next_layout`; each tag starts with the first |
| `master_width`, `masters`, `columns` | the start values of each tag for the tile layouts |
| `new_window` | `master` or `stack`: where a new window goes; one that comes late, while you type in another window, goes to the stack with both, so that your window keeps its place |
| `focus` | `click` or `follow_mouse` |
| `style` | how a new window looks: `opacity` from 0 to 1, and `effects`, a list of shaders as in `scene.apply` (#99); `chora-tiling` sets it once, when it takes the window; a look that another client asks for wins (see below) |
| `effects` | the window effects that tiling drives on its own windows, a list; `wobbly` bends a floating window while a drag moves it and shakes it after the release; only `wobbly` is allowed, because tiling has no task button for `lamp`, and the settings refuse `lamp`; the default is `[wobbly]`; `[]` turns it off |
| `bindings` | a binding with `MOD`, and its action; the default file uses every action of tiling at least once; the actions that every look has are spelled as in mc: `run: CMD` starts a shell command with `choractl run`, `close`, `give: NAME`, `drag`, `settings` (the settings of every view: light or dark, sound, clock, window motion; the arrows, Return and the pointer change them) and `keys` (the key list; `show_keys` of earlier versions still loads for one release) and `screencast` (`MOD+Shift+Print`: stops the screencast while one records, else asks a helper to record, which asks you first; `screencast.start` (privileged), `screencast.stop` and `screencast.state` are exported by tiling, xp, the construct and mc alike); tiling does not act on `terminal`, `launcher`, `chat`, `lock`, `power`, `screenshot`, `desk` or `cube` as a turn: such a binding is dropped with one warning that names its key, and the rest of the file loads, so that a command is a `run`; the same `bindings` and `test_accept_injected_keys` are the settings of every look; `volume: up`, `down`, `mute` or `{set: PERCENT}` changes the volume of the default sound output through `wpctl`, on a thread of its own and at most 2 seconds a call, and shows the volume, or why there is none, for 1.5 seconds as a notification that the next press replaces; the media keys `XF86AudioRaiseVolume`, `XF86AudioLowerVolume`, `XF86AudioMute`, `XF86AudioMicMute` (`microphone`), `XF86MonBrightnessUp` and `XF86MonBrightnessDown` (`brightness: up`, `down`) need no `MOD` |

The layouts and the default bindings follow the awesome window manager.
Each output has its own tags, and each tag its own layout and parameters.
When an output goes, its windows go to another one. The window with the
keyboard comes to the front. When all outputs that went are back, the windows lie as before, also in full screen. Those that showed join the
tag that shows there, and the others keep the number of their tag. They go back when the output
returns, except those that you moved meanwhile. A monitor that tells its
serial number is known on every connector, another one by the name of its output.
A window can be on several tags, and an output can show several tags. A
program that a binding or the program list starts opens its window on the
tag that showed at that moment, also when the person goes on to another tag before it comes. When it
comes a second or more after the start and the person went on in another window, it takes its place
without the keyboard, covers no window that fills the screen, and has the mark of one that asks for attention. The
tiles and a maximized window stand beside the open chat; a fullscreen window fills the screen below it. A
floating, maximized or fullscreen window leaves the tiles. A floating
window that nobody placed stands in the centre, and each further one a step
to the right and down. One that filled the screen has its size and its place again afterwards. It
stays above the tiles, also when one of them has the focus, and
above a fullscreen window when it was raised after it. A tile that is
raised over a fullscreen window ends the fullscreen, and a new tile puts a
maximized window back into the tiles. The dialog
of a window, as the one that asks for a file, floats from the start and
stays above that window, also when a click raises the window. A window that cannot change its
size, as some small questions, floats from the start too, and stays so when it can later;
the key of floating makes it a tile. A click or a
binding raises the window that it focuses, and so does `MOD+m` for the
window with the focus; the focus that follows the pointer raises nothing.
The max, fullscreen and magnifier layouts show the tile that had the focus
last. A program that asks for maximize before its window shows, as
LibreOffice does, gets a tile. The binding
`MOD+Ctrl+r` reads the file again. `give: NAME` gives the focused window
to the window manager `NAME` (D55), whoever owns it. The
[give keys](#the-keys-and-doors-of-every-look) `Super+Alt+1` to
`Super+Alt+4` need no line in the file, and the key list names them in one
row, `Super+Alt+2-4`. A binding `give: NAME` on another key works while
tiling runs. A key that `input.inject` sent presses no binding
([Injected keys](#injected-keys)). `MOD+BTN_LEFT` (`drag`) holds the
window under the pointer, and a floating window follows the pointer
within the work area of the tiling output under the pointer. A title bar
of a client-side decoration drags its own window in the same way. A drop
outside the outputs of tiling hands the window to the window manager
whose claim holds the drop point (D55). Without one there, or when the
hand-over fails, the window stays and goes back to the middle of its
output. `MOD+BTN_RIGHT` (`resize`), held on a floating window, moves the
corner next to the pointer, up to the edge of the work area; the corner
across from it stays. A window that tiles, or that is maximized or
fullscreen, keeps its size. A window in use that names an output of tiling
for its full screen, as a player does for a second screen, goes there.

The key list shows on `MOD+question` (Super and Shift with the key of the
question mark, on every keyboard layout) and on the button **Keys** of the
panel: a glass panel as wide as its longest word and 24 px more, so the
margin is 24 px left of the keycaps and right of the words, and as high as
its rows and 24 px more, centred on the current output, with the heading "Keys", the line
"Super+? shows this list again. Esc closes it.", a line **Mouse** with the
basics of the pointer (the Apps button starts a program, a click on a tag shows it,
the cross on the top edge of a window closes it, `Super+drag` moves a window, the gear opens the settings, the power icon locks the screen, logs out, restarts or shuts down) and the rows of the
bindings with `MOD` and of the volume and microphone keys in the groups Windows (the first rows are Move focus,
`Super+J` and `Super+K`, and Last used window, `Super+Tab` and `Alt+Tab`), Other looks (titled "Other looks: xp, media center, construct"; the give keys in one row, `Super+Alt+2-4` Move window to another look), Layouts and screens, Tags,
Programs and System: the keys on a keycap in JetBrains Mono, then the words of the
action in Inter ("Move focus"; the actions that every look has are named as in the other looks, `run` shows its command unless a label names it). Each group is
whole in one of two columns, and the columns are as even as they can be.
The rows of a group go in the order of a person, not of the keys, rows
are 24 px apart with caps of 20 px, or 22 px with caps of 18 px, or 20 px
with caps of 18 px when the output is low, so the keys and their
descenders sit in the cap on the baseline of the words; every keycap has
6 px of padding on both sides, and the words of a column start at one x. The keys are
spelled as the key list of every look spells them (`chora_kit::keysheet`): `Super+drag`, `Super+/`, `Super+Enter`, `Super+Esc`, a letter in capital as in `Super+J`.
The option `labels` names a binding in its own words, by the binding as the
file spells it, for example `MOD+Return: Open a terminal`. Without it the row has the
words of its action in the language of the session (English or German). The tags 1 to 9 take
one row, a binding with the words of another joins its row, and the
media keys of the volume take one row, `Vol+ / Vol- / Mute` with the words
"Volume up / Volume down / Mute sound". The list is built each time it opens and again when the
settings reload, so a binding that the file gains shows at once. It takes
the keyboard with `focus_node` while it shows: `Esc`, `MOD+question` or a
click outside closes it, and the window that had the keys gets them back.
`MOD+F1` and `MOD+slash` do the same as silent aliases. On a keyboard with
the slash on Shift and 7, as the German one, `MOD+slash` is `MOD+Shift+7`,
which moves the window to tag 7.

The list stands beside the open chat; where it has no room there, the chat closes.

In tiling, mc and the construct the key list and the settings also close when
a window takes the keyboard, such as a terminal that you start while they
show, or another look, such as the desktop in a face that you click. In mc a window lends them its keyboard and has it back when they close.
In a face of the cube the sheet of the construct keeps the keyboard instead.

`MOD+Shift+space` goes to the next layout, `MOD+Ctrl+Shift+space` to the
previous one, and each shows the layout chip, a glass chip in the middle of the
output that names the new layout ("Fair") for 700 ms; the chip is as big as the word that the renderer measured plus 24 px left and right and 16 px above and below, so the word sits in its middle. `MOD+space` is the
launcher.

Each window sits in a group of its own, `tw-ID` in the scene. The group
carries the position and holds the border, `tb-ID`, a shader node that
`chora-tiling` writes to `$XDG_RUNTIME_DIR/chora-tiling/border.frag`, and
the clip `tc-ID`, which rounds the corners to `look.radius`. In it the group
`tz-ID` holds the surface: it is the `parent` that a query of a window finds.

The focus mark is the border: the focused window has a 2 px gradient at
135 degrees from `look.palette.accent` to `accent_2` (the same colour twice
makes it solid), the others `line`, and a window that asked for attention
`urgent`, without blinking. Your keys stay where you type. Under the border each window has a shadow, drawn by
a shader of `chora-tiling`: `0 4 12` at 25 % for a window without the
focus and a glow in `accent`, `0 0 24` at 50 %, for the focused one. The group of a window
holds, from the bottom, `ts-ID` and `tf-ID` (the two shadows), `tb-ID`
(the border in the line colour), `tg-ID` (the gradient) and `tc-ID`. The
mark cross-fades by the opacity of `tf` and `tg`.

The focused window also wears a close button, so that the mouse reaches
what `MOD+Shift+c` does (a beginner finds no other way): a round button of
20 px in the `surface` colour with a `line` hairline and a cross in `muted`,
on the top edge of the window, 16 px from its right corner, half of it over
the edge. A click of the left button closes the window; under the pointer
the cross turns `urgent`. It fades in with the focus, shows on no other
window. In fullscreen it sits inside the top right corner of the screen, 8 px
down, since half of it would be off the screen. On a window that floats the button and the grip lie wholly above the
edge, off the buttons of the program. Without the room for that they do not show on a dialog, and stay on the edge of another window. A program that draws a title
bar of its own keeps its buttons free: a maximized window of it shows neither the button nor the grip, and on its tile both keep their own size
in a large text size. It is the group `tx-ID` after `tc-ID`, with
the clear square `txd-ID` of 24 px that takes the click, the disc `txc-ID`
and the two strokes `txa-ID` and `txb-ID` of the cross. `tests/gate-tiling-close.sh` and
`tests/gate-tiling-close-full.sh` check it.

Left of the close button the focused window wears a grip, a pill of 36 by 20
px in the same colours with six dots in it, so that the mouse moves a tile
as the keys that swap a window do: press on the grip, move over another
tile and let go, and the two swap their places. Let go on another screen of
tiling, the tile goes there, as with `Super+drag` and `move_to_next_output`:
to the tags that show, and into the place under the pointer. A
floating window follows the pointer from its grip, as with `Super+drag`. A
drag in the window itself is the client's (a terminal selects text). The grip
is the clear `txg-ID`, 24 px high, over the pill `txp-ID` with the dots
`txh0-ID` to `txh5-ID`; `tests/gate-tiling-drag.sh` checks it.

While the grip is held and the pointer moves, a strip shows beside the bar, at
the end with the numbers of the tags: under a bar at the top of the screen, over
one at the bottom. It has a cell for each tag, and one with the word of the floating layout,
or of the tiles when the window floats already. The window goes to the tag, or
floats or tiles, when the button goes up on a cell, as with `move_to_tag` and
`toggle_floating`. The strip goes with the pointer to another screen of tiling,
where its cells then count. A box marks the place that a tile gets when the
button goes up beside the strip. A cell on which the strip comes up under the
pointer counts once the pointer left it. A window that fills the screen or lies on the floating
layout has the numbers only. The nodes are `tiling-strip`, `tiling-strip-1` to
`tiling-strip-9`, `tiling-strip-float` and `tiling-strip-slot`; the same gate checks them.

The space between the masters and the stack takes a drag too: the share of
the masters follows the pointer, as with `inc_master_width`, in the four
tile layouts. Under the pointer a pill of 56 by 4 px in `muted` shows in its
middle. It is the group `tsg-OUTPUT` below the windows, with the clear
`tse-OUTPUT` that takes the drag and the pill `tsm-OUTPUT`. Without an inner
gap there is no space to drag.

With `look.animations` (on by default) every motion of a window and every change
of its colours takes 220 ms.
A new window grows out of the centre of its tile, opaque so that it is never
see-through over a neighbour; a window that a layout change, a swap or a change
of the master width moves slides to its tile; a window that gets a new size
keeps its old picture while its box takes the new size, and that picture
fades out in 150 ms once the box rests; a change of the gaps, of the border width or of the corners
moves and sizes the frame, the borders and the shadows with the window; the
windows that a tag switch brings in slide in from the side, by one output
width, in the direction of the tag. The focus mark cross-fades in 120 ms; the key list and the layout chip fade in in 140 ms. Nothing
bounces and nothing moves while the scene is still, so an idle scene draws
no frame. `animations: false` makes every change at once; `shadows: false`
hides the shadows. A reload or a change of the theme rebuilds the windows
without motion.

With `modifier: Super`, no `Super` chord that no binding uses reaches a
program: `chora-tiling` grabs `Super+KEY`, `Super+Shift+KEY` and
`Super+Ctrl+KEY` for the letters (also `ö` and `é`), the digits, the punctuation, `F1` to
`F12`, the navigation keys and `Print`, and swallows the ones that the
file does not bind, so `Super+q` types no `q` in a terminal. A swallowed
chord shows the hint "Super+Q does nothing here. Super+? shows all
keys." on the chip for 8 seconds, at most once in 10 seconds and not while
the key list shows; `Super+q` stays unbound, as in the awesome keymap, and
closes nothing (`MOD+q: close` in the file binds it). A key that
the file binds keeps its action. With `modifier: Alt` nothing is
swallowed: programs keep `Alt+b` of readline and `Alt+Left` of a browser.

`chora-tiling` exports methods for other clients (see
[Plugin methods](api.md#plugin-methods)). The methods for layouts, tags and
the focus answer with the layout info of the current tag, as `set_layout` does, which includes the gaps in use as `gap_outer` and
`gap_inner` besides `gap`. The `gap` of `set_layout` lasts until the plugin
starts again: the file does not keep it, and a
later `settings.set` or `settings.reload` leaves it as it is.

| Method | Parameters | Does the same as |
|--------|------------|------------------|
| `set_layout`, `get_layout` | see [API](api.md#plugin-methods) | the layout of the current tag |
| `next_layout` | none | `next_layout` of the bindings: the next layout of the current tag, and shows the layout chip |
| `restore_minimized` | `output`, the current one by default | `restore_minimized` of the bindings: shows the window again that was minimized last |
| `show_keys` | none | `MOD+question`, `MOD+F1` and `MOD+slash`: shows the key list, or hides it |
| `show_settings` | `row`, none by default | `MOD+s` and `MOD+comma`: shows the settings of every view, or hides them; with a `row` (`look`, `sound`, `clock`, `motion`, `terminal` or `hears`) it shows them with that row chosen, as the volume word of the bar does |
| `show_helper` | none | as `MOD+a` (`run: chora-chat`) does: opens the chat with the helper and gives its field the keyboard; the helper word of the bar calls it, and the click that did so counts as the act of the person |
| `hide_keys` | none | hides the key list or the settings when they show, else nothing; the Apps list (`chora-tiling --launch fuzzel`) and the power menu call it before they open, so one overlay shows at a time |
| `get_tags` | none, see [API](api.md#plugin-methods) | the tags of each output, for a panel |
| `window.give` | `surface`, and `to`: a client name | `MOD+BTN_LEFT` with a drop on another window manager: hands the window to `to` (D55), and answers with its id |
| `starts_here` | `token`: the activation token of a start | nothing by hand: the program list calls it, so that the window with that token opens on the tag that shows now |
| `view_tag` | `tag`: a tag number | `MOD+1` to `MOD+9` |
| `move_to_tag` | `surface`, `tag` | `MOD+Shift+1` to `MOD+Shift+9`, for this window |
| `focus` | `surface` | a click: focuses and raises the window, and its output; a window that shows nowhere only gets the urgent mark |
| `focus_next`, `focus_prev` | none | `MOD+j` and `MOD+k` |
| `switch` | `step`: `next`, `previous` or `choose` | `Alt+Tab`, `Alt+Shift+Tab` and the release of Alt: the windows by last use; for the construct, which holds the key over a face |
| `swap_master` | `surface` | `MOD+Ctrl+Return`, for this window |
| `settings.get`, `settings.set`, `settings.reload` | see [API](api.md#plugin-methods) | an edit of the file and `MOD+Ctrl+r` |

`chora-tiling` connects with `resume` (see [API](api.md#ipc-methods)). It
keeps the tags and the layouts of each output, and the tags, the states
and the stacking of each window, in the `meta` of its nodes, under the
keys `kept.1.*`. A restart within the grace time rebuilds them from
there; it also reads the keys of earlier versions (`window`, `current`,
`tags:<output>`) and then removes them. In a flavor or a view,
`choractl restart tiling` does that after a rebuild.

Another client changes the opacity, the effects or the meta of a tiling
window with an `update` of the window (D58). The core asks
`chora-tiling` with `node.requested`, and `chora-tiling` applies it,
except its own meta keys (`kept.1.*` and those of earlier versions). It
does so on its root group `tiling` and the group of each window too. A layout or a
tag never changes the opacity or the effects, so the requested look
stays across relayouts, layout changes, tag moves and restarts with
`resume`. The `style` applies only when `chora-tiling` takes a new
window, so a requested value wins over the style for that window.

`chora-tiling` claims the box around the work areas of its outputs
(D55). `--output NAME` limits it to some outputs, as for `chora-xp`, and
can come more than once. So each window manager takes its own outputs.
It leaves a new window that the core reserves for another client to that
client. When the last of its `--output` outputs goes, it gives its
windows away, and another window manager adopts them. When one of its
outputs comes back, it takes new windows again, and the old ones that
nobody adopted. So do `chora-xp` and `chora-mc --manage-windows`. Next
to `chora-xp`,
tiling needs `modifier: Super`: with `Alt`, tiling grabs Alt+Space for
its launcher, and the system menu of XP does not open.

## chora-mc (experimental)

!!! warning "Experimental"
    `chora-mc` is an experiment. The packages install it, but its
    methods and files change without notice.

`chora-mc` connects with the client name `mc`. It is a voice-first
desktop without window management: the whole screen shows one scene at a
time on the first output, and quiet regions around it show the context:
the running head and the clock, what the voice agent does, notes and a
docked terminal. The voice agent and small collector scripts fill the
scenes through methods; the plugin reads no sources itself.

`chora-notify` is the server of the notices, and `chora-mc` prints them in
its margin column, between the chat and the keys: those that stay until a
click first, then the newest, three at most, with the count in the head and
`Clear` beside it. A click on a notice does its action and takes it away.
While the chat is open, one line under its head counts them; while the
column hides, `chora-notify` shows its card (see
[chora-notify](#chora-notify)). mc has no flavor target, so its start runs
both:

```sh
chora -- sh -c 'chora-notify & exec chora-mc'
```

By default mc claims no windows: it shows its scenes, for example as the
source of a plugin pane beside chora-construct or chora-tiling. With
`--manage-windows` it is a window manager: it claims the work area of its
outputs, below the header and above the footer, and the core gives it the
new windows there.

With `--manage-windows` and without `--output`, mc fills every screen, and
leaves one that another window manager claims. Each screen shows a page of
its own, with its header and its footer, from the one list of pages. The
margin column, the left side and the drawer stand on the main screen, the
first of `choractl outputs`. A page stands on one screen: the next and the
previous page skip those of the other screens, and a direct way to such a
page, as a number or the overview, moves the keyboard to its screen. The keys
act on the screen in use (`in_use` of [`output.list`](api.md#ipc-methods)): the
one with the keyboard after a key, the one under the pointer after a click. A
new window opens there. When a window ends and its screen then shows a page
without a program, the keyboard goes back to the window on another screen that
had it before. When a screen goes, its page stays in the list and
its program runs on, and the screen shows the page again as it comes back.
While the main screen is away, the column stands on another one.
After a restart of mc, as after a crash, each screen shows its page again and
the window or the page that had the keyboard has it, unless the person writes
in another look by then. So do xp, tiling and the construct.

A scene of `chora-mc` is not a view of D35. It is a YAML file
`NAME.yaml` in `$XDG_CONFIG_HOME/chora/mc/scenes/`: a grid of panels, each
with a title and lines, or one app (a shell command, or a content of kind `app`) whose window
fills the text block below the head, without
a frame. The plugin has the built-in scenes `agenda`, `agents`, `mission`
(Mission Control), `morning` (the morning paper), `overview` (all
scenes in their order as `N  Title`; `Super+o` shows it, and a click on
a line shows that scene) and `terminal`. A file of
the same name replaces a built-in scene. A grid has 1 to 24 columns and
rows; without `grid`, a scene has 4 columns and 3 rows. A wrong file, or
a scene that the core refuses, is left out with a line in the log; the
other scenes stay.

```yaml
# ~/.config/chora/mc/scenes/day.yaml
grid: [2, 2]          # optional: columns and rows, [4, 3] without it
chapter:              # all optional: the place, the name, the date
  number: "2"
  title: Day
  running_head: Week 44
panels:
- id: mail
  cell: [0, 0, 1, 1]  # column, row, width and height in cells
  title: Mail
  style: {base: body, color: accent}   # a style of the settings, changed
- id: agents
  cell: [1, 0, 1, 2]
  title: Helpers
```

Each scene of panels or of an app has a head in the style of the LaTeX
package classicthesis: the running head in the header (see the regions below),
and the number and the title of the scene as `chapter.layout` sets. The panels
share the text block, one column of `page.measure` per column of the
grid. A line `TIME<tab>TEXT` puts the time in the margin column left of
the text, flush right, and the text wraps under it. A panel names the
styles of its lines, its title and its notes with `style`, `title_style`
and `note_style`; each takes a `base` (by default `body`, `heading` and
`margin`) and changes single fields. A panel may set `empty`, words that
show in `muted` while it has no lines, so that a page without data says
what it is for: the agenda says `Nothing planned today.` A panel that
stands alone on its page, as that of the agenda, grows with its lines, and
the page scrolls to the last one.

All scenes share the `page` of the settings, so that the text block
and the head stay in place from scene to scene. A scene may set its own
`grid`, and `chapter.layout`, also `none` for a scene without a head.
Columns of a grid leave room for the margin of the column to their
right. A panel may set a `rule`, a color of the theme for a hairline left
of it. There is no rule at the left edge of the text block and none
beside an empty panel. For context that steps back, a panel may also set
an `opacity` from 0 to 1 and a `blur` radius in pixels up to 16
(`plugins/chora-mc/blur.frag`).

The methods marked privileged start programs: a caller on a client
socket needs `methods.privileged` besides `methods.call`.

mc also follows the events of the voice agent (D65); it subscribes to
`voice.*`. `voice.state` with a `name` sets the sub-agent that it names,
such as `coder` or an ACP agent of the voice agent, as `agent.set` does;
`voice.remove {name}` removes such a sub-agent. Data that mc does not
take only goes to its log, since the emitter gets no answer. Other
clients use `agent.set` and `hud.say`.

The HUD host `chora-assistant` draws the voice HUD of mc with the folder
`plugins/chora-mc/hud` ([HUD folders](hud.md)): the state, the sentences
and the questions of the voice agent, and it claims the indicator of the
agent. mc takes no state of the agent itself but the state of its
microphone and no `voice.say`, and claims no indicator. A question of
`voice.confirm` keeps a place in the margin column for the card of the
host: the chat, the notices and the keys make room for it, the task card
of the screencast stays, a hidden column shows until the answer, and `mc.chat.slot` names its box, or
`null` where no column fits; it still shows the helpers that `voice.state` names. A click
on the column of a helper in the scene `agents`, or on its row in a
region, calls `assistant chat.show {name}`. While the event `assistant.chat` of the client
`assistant` says that the chat is open on the output of mc, the content
`chat` of the margin column holds it: the texts with `folds: true` fold into their head and the count of their lines
with `Show` flush right, the key list goes, and mc emits the box under the
head `Chat` as `mc.chat.slot {output, rect}` (`rect` is
`[x, y, width, height]` on the output, `null` when the chat closes). The
page keeps its place. `mc.line.slot {output, rect}` names the text block
of the page down to the links of the footer, for the spoken words of the
host, which stand on the lines of the page there. The host tells with
`assistant.word {word, muted}` that its word or the badge of a muted mic
in the header changed, and mc ends the date before it at once. While the chat is closed the content `chat` is the
door `Chat with a helper ...` with the key of the chat flush right; a
click on it asks the host to open the chat. mc names its theme to the host
with `look.theme {theme}` at its start, when its settings change and on
`assistant.ready` of the host, and the host draws the mc folder in that
theme.
The host emits `assistant.chat.keyboard {on}` when the field of the chat
gets or loses the keyboard, each change in its order, also a loss and a return that come between two looks of the host; a test that sends Esc waits for `on: true`.

| Method | Parameters |
|--------|------------|
| `scene.show` | `name`, and optional `output`, by default the screen in use; the scene fades in, the old one fades out; a scene that another screen shows stays there |
| `scene.list` | none; answers `scenes` in their order, `current`, the one on the screen in use, and `screens`, the scene of each screen by its output |
| `scene.save` | privileged. `name`, `grid`, `panels` or `app`: a shell command or the name of a content of kind `app`, such as `shell`; writes the file |
| `scene.rename` | privileged. `name` and `to`: renames the scene file and its entry in `order`; a built-in scene without a file has none to rename |
| `scene.move` | privileged. `name` and `to`, the new number from 1: the scene moves there in `order`, which the settings file keeps, and every number shows anew at once. The scene of an app stays at the end |
| `panel.set` | `scene`, `panel`, `lines` and an optional `title`; until the next start; not for the scenes `agents` and `overview`, whose panels mc writes itself. A line with a tab puts the part before the first tab in the margin |
| `hud.set` | privileged. `state`, for example `listening`, `thinking` or `working`, and `text`; both empty hide the line. The line shows the last 160 characters of the text, from a word on |
| `hud.say` | privileged. `text`, `duration_ms` and an optional `state`: the text shows word by word over the duration, the time that the voice takes to speak it; past 160 characters the first words leave the line |
| `starts_here` | `token`: the activation token of a start; nothing by hand: the program list calls it, so that mc knows when the program of the window with that token started |
| `app.open` | privileged. `command`: a shell command that starts in a scene of its own, with a head and the next number. The scene goes when the program has no window left and has ended, so `ls` leaves no scene behind |
| `region.list` | none; answers the current `scene`, each region with `shown`, `visible` and its `contents`, and each content with its `kind`, `title`, `text` and whether its app runs |
| `region.toggle` | privileged, because a docked app starts. `region` and an optional `shown`; without it the region flips. Answers `shown` |
| `region.put` | privileged. `content`, `region` and an optional `slot`: the content goes there over the rules, until the next start. Without `region` the content follows the rules again |
| `content.set` | `content`, `lines` and an optional `title` of a text content |
| `content.add` | `content` and `line`: adds a line to a text content, such as a note; the oldest go after 12 lines |
| `region.solo` | privileged. `content`, `region` and an optional `shown`: the content shows alone in the region over any scene, such as the test overlay in the drawer; without `shown` it flips. Hidden again, the region shows as before. Answers `shown` |
| `agent.set` | privileged. `name` and optional `state`, `task`, `said`, `voice`, `plan` (lines), `question` and `log` (the last lines of its transcript): adds an agent or changes it; a missing field stays. The `state` is a name of `states`. The `agents` scene shows the state, the question, the task, the plan and the last words, in as many columns as agents: one agent takes the whole width, two take half each |
| `agent.focus` | `name`: shows the `agents` scene with this agent alone in `agent-1` and its transcript in the other `agent-N` panels, newest last; an empty name shows all agents again |
| `agent.remove` | `name` |
| `agent.list` | none; answers `agents`, each with `name`, `state`, `task`, `said`, `voice`, `plan`, `question`, `log` and `since` (the time of its first report) |
| `notify.push` | privileged. `title`, an optional `body` and an optional `urgency` (`low`, `normal` or `critical`): shows a notice through `chora-notify`, the only notification server beside mc, as `notify.show` does (`critical` stays until a click, the others show for its times; a `critical` title begins with `Urgent:`, once); the column prints it, else the card shows. An error when `chora-notify` does not run |
| `notify.clear` | privileged; closes the notices that mc showed, the last 32, and that `chora-notify` still holds |

New text writes itself, as Write of manim: a soft front draws the
outlines line by line, and the fill follows. This happens when a scene
shows and when `panel.set` changes the text of a panel: then the title, if
it is new, and the lines from the first that differs; the same text
again changes nothing. The effect is `plugins/chora-mc/write.frag`, and
the `animate` of the core moves its uniform `progress` from 0 to 1.
When the animation ends, the plugin removes the effect, so a page that
rests costs no shader pass. After the watchdog of the core dropped the
effects of `chora-mc` (`effects.dropped`), new text shows at once and no
panel blurs, until the settings change; that change builds the page
anew, with the blur.

The page of each scene, with its head and its panels, carries the tag
`meta:pane=NAME`, also while the scene is hidden. Another plugin finds it
with the selector `owner:mc meta:pane=NAME` and shows it through its node
texture; chora-construct does so for a plugin pane. The root group `mc`
carries the same tag with the scene that shows: it holds the regions and
the background too, so a pane of it shows the whole output of mc, and the
construct prefers it. While such a pane is flown into, the construct calls
`pane.focus` of mc, which gives the keyboard to the app of the scene, else
to its page.

A window that no scene started, for example from a launcher, gets a scene
of its own without a head, which goes with the window. So does a window
that another window manager gives to `mc` (D55): mc claims its whole
output, as a window manager does. `window.give` with `surface` and `to`
hands the window of a scene to another window manager. The scene of the
window goes with it, and the scene before shows, without the keyboard.
`--output NAME` puts the scenes on that output only, and leaves the
others to other window managers.

A new window takes the keyboard. The exception is a window that an
`app.open` call started: voice and agents make these calls, and such a
window takes the keyboard only with a click. So does the window of a
program that needs a second or more to open while you go on in another
window, or type on a page: your page stays, and a notice names the page where
it waits; a click on the notice goes there. A
binding that shows a scene gives the keyboard to the window of that
scene, or to none. A click on a line of the overview does the same. When a window closes,
the scene that shows next takes the keyboard. A link that you click in
one program and that opens in another one, as in a browser that runs
already, turns to the page of that window. A click on a window or a
docked app gives it the keyboard. A toggle or a solo by key gives the
keyboard to the docked app or back. Other methods never move the
keyboard themselves: not `scene.show`, `agent.focus`,
`region.toggle`, `region.solo`, `region.put`, `content.set`, `hud.say`
or `agent.set`.

The settings of D62 are in `chora/chora-mc.yaml`. Edits by hand apply
with `settings.reload`:

- `themes`, the colors of each theme by name (the theme is the setting
  `appearance.dark` of [System settings](#system-settings)), at
  least a `background`. A color that a theme lacks comes from the
  default theme of the same name in `mc.yaml`.
- `scale`: the font sizes as steps of a modular scale (`base`, `ratio`),
  and the `baseline` grid; each line of text is whole lines of the grid.
- `styles`: named styles with `base`, `family`, `weight`, `style`
  (`normal` or `italic`), `size` in pixels, `em` of `scale.base` or
  `step` of the scale, `color` (a name of the theme
  or RGBA), `line_height`, `letter_spacing` in em, OpenType `features` and
  `uppercase`. A `family` may be a list, `TeX Gyre Pagella, DejaVu Serif`:
  the plugin asks fontconfig and the directories of `CHORA_FONT_DIRS` and
  uses the first name that the machine has, so that the page is set in a
  serif and not in a second sans without Pagella. Nothing is under 14
  pixels at the default scale: the running head and the clock are the
  `label` size. The plugin uses `chapter`, `chapter_number`, `running_head`, `heading`, `body`, `margin` and `hud`;
  the built-in scenes also use `data`, `mono` and `lead`. The
  [style guide](mc-style.md) gives the rules that the styles follow.
  The default sets TeX Gyre Pagella with small caps and old-style figures
  for the text. The packages install it to `/usr/share/fonts/chora`; from a
  checkout, add `dist/fonts/tex-gyre-pagella` to `CHORA_FONT_DIRS`. Inter
  with tabular figures (`rsms-inter-fonts`, on Arch `inter-font`) sets
  the running head, the notes and the HUD.
- `chapter.layout`: `number` (the number in the style
  `chapter_number`, a hairline bar from the baseline to the capitals,
  then the title in spaced capitals on the same baseline, such as
  `3 | AGENDA`, at the left edge of the text column) or `none`.
- `page`: the `measure` of a column of the grid, the `margin` column and
  the `gap`, in em of `scale.base`. All scenes share it.
- `min_panel`: the least width and height of a panel, in em of
  `scale.base` (default `[14, 8]`). Where the columns of the grid would
  be narrower, the page shows fewer columns and the panels wrap into new
  rows in reading order, each at the top-most, then left-most place
  below the panels before it; an empty panel takes no room. A row is
  never lower than the least height, except a row of only empty panels
  that say why they are empty: it is as high as those words (two lines),
  so that every such message shows at 1280 by 800. A page that is longer than the
  output scrolls with the wheel between the header and the footer.
- `write`: `enabled` (default `true`) and `duration_ms` (default 900).
- `order`: the scenes in their order (default `agenda`, `morning`,
  `agents`, `mission`, `terminal`, `overview`). The number of a scene is
  its place. First come the scenes of the list. The others follow in the
  order they appear, such as new scenes and those of `app.open`, so that
  the numbers before them stay. `Super+Right` and `Super+Left` follow the order. A
  scene file may set its own `chapter.number`. On a page, which has no
  program, Right and Left alone turn the page as well, Home and
  XF86HomePage alone go to the first page, and Escape goes
  back one step: it closes the full key list or the content that shows
  alone in a region (`region.solo`), else it shows the page that
  showed before. The page of a window (a program that mc adopted, or the
  window of an app scene) shows the column beside the window, with its
  doors and the key list. A window gets every key that it needs in normal
  typing, so mc takes no plain key from it: after `Super+Right`,
  `Super+Left` or a start of the program the window has the keyboard, and
  only the bindings with Super act. A program that a remote starts at the
  Programs door, with arrows and Enter, leaves it to its page. A page that you reach with a plain key
  of a remote (Right, Left, Escape, Home) keeps the keyboard, so Right,
  Left and Escape still turn it and go back; Enter gives the window the
  keyboard, and a click on the window does too. The key list beside the
  window names the plain arrows and `Enter`, **Type in the window**, while
  the page has the keyboard; while the window has it, the arrows with Super
  and the key that closes the window, but not `Esc`, which goes to the window. A remote without Super
  leaves the window by its Back key: `XF86Back` (the binding `back`)
  takes the keyboard from the window to its page, which then keeps it as
  after a plain turn, and on a page it goes one step back as Escape;
  `XF86HomePage` goes to the first page. Both keys are bindings that mc
  grabs without a modifier like the media keys, as a window manager with a
  claim (`--manage-windows`); no other plain key is taken from a window. The launcher, `run:
  fuzzel`, is the list of the installed programs, and text that finds
  nothing shows the list again under the row `Nothing found for "TEXT"`.
- `default_scene`, and the `bindings` with the actions `next_scene`,
  `previous_scene`, `back`, `scene: NAME`, `run: COMMAND`, `give: NAME`, `drag`,
  `keys`, `chat`, `lock`, `power`, `screenshot`, `volume: up|down|mute`,
  `toggle: REGION` and `solo: {content: NAME, region: REGION}` (as
  `region.solo`; no key has it by default. For the test sheet of
  `tests.py`: `Super+F12: {solo: {content: overlay, region: drawer}}`).
  `give: NAME` gives the focused window to the window manager
  `NAME` (D55), as the
  [give keys](#the-keys-and-doors-of-every-look) do. `drag` is for a pointer button
  (the default `Super+BTN_LEFT`) and works with `--manage-windows`: a
  window of mc that is pressed and let go on the area of another window
  manager goes to that one. mc moves no window itself, so a release
  elsewhere changes nothing.
- `test_accept_injected_keys`: `false`; for tests only, the bindings
  take the keys of `input.inject` as keys of the user, and the hits and
  the agent columns its pointer presses (see
  [Injected keys](#injected-keys)).
- `voice_hud`: the only value is `host`, the HUD host `chora-assistant`
  (see above). The old values `true`, `false` and `own` do nothing
  ([Keys that moved](#keys-that-moved)); every other value is refused.
- `states`: the states of `agent.set`, each with a `sign`, a `color` of
  the theme and an optional `label` for the agents scene. The default has
  `idle` ○, `listening` ◉, `thinking` ◌, `working` ●, `speaking` ◐,
  `question` ● (has a question), `blocked` ✕, `done` ✓ and `asleep` ☾:
  blue hears or thinks, green works or is done, the accent speaks, amber
  needs you, red is blocked, muted rests. The themes have the colors
  `green`, `amber`, `blue` and `red` for them.
- `regions`, `contents`, `rules`, `preset` and `presets`: see below.

### Regions

The regions around the page follow the Emacs package
[auto-side-windows](https://github.com/MArpogaus/auto-side-windows): rules
put each content into a region and a slot, and a key shows or hides a
region. The page itself never moves when a region shows.

```text
 ______________________________________________________
|  header:  1  AGENDA       LISTENING   FRIDAY 16:08   |
|        |                                  |          |
|  left  |  margin   the page of the scene  |  right:  |
|        |                                  |  NOTES   |
|      __|__________________________________|__        |
|     |  drawer: a docked terminal (foot)     |       |
|     |_______________________________________|       |
|  footer:  words of the agent          15:15 Call    |
|______________________________________________________|
```

- `header` and `footer` are lines over and under the text block, each
  `size` lines of the baseline grid high. Their contents stand side by
  side: a slot below 0 goes left, 0 in the middle, above 0 right. The
  right end keeps its place, the left end comes next, and a text that
  does not fit ends in an ellipsis.
- `left` and `right` are columns beside the page, `size` lines of the
  baseline grid wide, their contents one under the other with a title in
  the style `label`. The right side is the margin column: it is 26 per
  cent of the output wide in whole lines, from `size` lines (336 pixels
  at 1280) up to a third more (448 pixels at 1920), with a gutter of two
  lines at the edge of the output and one of two lines between it and the
  text block, and a hairline in the middle of that gap. The page leaves
  room for a side that has contents, so that its text never moves; where
  both sides would leave the text less than three quarters of the measure
  of one column, the sides do not show. The columns of the grid that do
  not fit wrap into new rows.
- `drawer` is a sheet of `size` lines over the bottom of the page, up to the
  right side while that shows, with a hairline above it, for a docked app.

A region shows only with something in it. Whether it shows comes from a
toggle, else from the `regions` of the scene file (for example
`regions: {right: false}`), else from the preset, else from `shown` in
`regions`. The app window leaves the header, the footer, the drawer and
a shown side free. A toggle stays for all scenes.

The pointer works on the items that a click acts on: a row of the key
list, a helper in a region, a row of a page with a time and a line of the
overview. Under the pointer an item shows a focus mark, a bar 2 pixels wide and as high as the capitals
in the `text` color, 12 pixels left of it. A click on a key row
does what its key does, a click on a helper opens the chat with it, a
click on a line of the overview shows that scene, and a click on another
row of a page makes mc emit `mc.row.chosen {scene, panel, index}`.

The `contents` are named. Their `kind` is one of:

| Kind | Shows |
|------|-------|
| `head` | the running head of the scene: its number, and `chapter.running_head` or its title; the name of an app |
| `clock` | the time as `date` formats it with `format`, each minute anew |
| `state` | the `state` of `hud.set` and `hud.say`, in the accent color |
| `hud` | the `text` of `hud.set` and `hud.say` |
| `agents` | each agent of `agent.set` and each helper that `voice.state` names: in a line the sign and the name in the color of its state, in a side one row each, the sign in the color of its state, the name in `text` and the state and the task in `muted`, at most four, then `+N more`; the host never draws these rows beside the column of mc |
| `text` | a `title` and `lines` that `content.set` and `content.add` change; with `empty: true` it shows `Nothing new.` (`Nichts Neues.` in a German session) in `muted` under its title while it has no lines,; with `folds: true`, a line that starts with `HH:MM` and two spaces is a note: the time in the style `margin`, its words in the reading face at a hanging indent, one line for each note, and while the chat is open only the head with the count, `NOTIFICATIONS  0` too |
| `chat` | the chat of the HUD host in a side: a door while it is closed, the head `Chat` with the state word of the first helper (`No helper` without one), or `Esc  Close` and the box of the chat while it is open (`Close` alone while a program has the keyboard and gets Escape), and the place of the question card while a helper asks; the header of the host says `No helper is set up.` when there is none. When the host does not answer, a red notice says so. The helpers of voice go when voice ends |
| `keys` | the key list: six rows of a key and its words, made from the bindings and pinned to the foot of a side under a hairline; the binding `keys` (`Super+question`) shows all keys and then the six again. The full list goes by task, not by key name: the keys, the page (the two arrow keys are one row), the scenes, programs, on a page with a window the key that closes it, the chat, the column, the header and the footer, the rest, the give keys `Super+Alt+1-4` in one row, the lock, the power menu, the screenshot, the settings, the two volume keys in one row, the mute key and `Esc`, in the words of the six rows. The binding `settings` (`Super+comma`) puts the [settings of every look](#the-settings-on-the-screen) in the place of the list. While it shows, the side that holds the list has only the state line above it; the other sides keep their content. A binding of `keys` after the first has no row. A thin space follows the plus before an arrow |
| `doors` | the doors of the actions that have a key, in two lines at the foot of a side under the key list: `Programs` (the launcher), `Lock`, `Power` (the power menu), `Screenshot`, `Settings` and the volume (`Volume 40%`, or `Muted` or the words of a failure). A click acts as the key; a click on the volume opens a level control with `Mute`. The volume is read every 5 s and after each change |
| `notices` | the notices of `chora-notify` in a side: a head with their count and `Clear`, then the title, the time and at most two lines of text of each. Nothing shows while there are none |
| `screencast` | the task card Record a chora screencast in a side: its title, the state (`Not recording` or `Recording the screen`) and the door `Start` or `Stop`. No rule puts it on the screen; add one such as `{content: screencast, region: right, slot: -3}` or call `region.put`. `Start` asks the first helper to record; the helper asks you first, through the question card of the HUD host, and starts the recording with `screencast.start` of mc (privileged, as every call that records the screen). `Stop`, the key `Super+Shift+Print` and `screencast.stop` (by voice too) end it at once. The shared script `screencast.sh` records the screen with the keyboard (`choractl outputs --screen`) into `Screencasts` in the videos folder with wf-recorder (a package that a look needs for it) and keeps a critical notice "Recording the screen" on the screen, in every look, until the stop; without chora-notify or notify-send, and without wf-recorder, nothing records. The key has no row in the key list, which holds 21 rows at 720 pixels |
| `app` | a docked `command`; `{NAME}` in it is the color NAME of the theme as RRGGBB |

Each content may set a `style`. The `rules` are a list, and the first
rule that matches a content wins. A rule names a `content` or a `kind`,
optionally the `scenes` by name or `@app` and `@page`, and the `region`
and `slot`. A rule cannot put an app into a line.

`toggle: REGION` as a binding shows or hides a region. A region with a
docked app works as a quake terminal: the first press starts the app and
gives it the keyboard, a press while the app has no keyboard gives it
back to it, and the next press hides the region and gives the keyboard
back to the scene. When the app ends, its region hides. A drawer that a
preset or a scene shows starts its app when the settings load.

The default bindings are `Super+Home` for the agenda, `Super+Return` for the terminal
scene, `Super+x` to close the window of the page, as `Close window` in the
footer does, `Super+n` for the right side, `Super+Up` and `Super+Down` for the
header and the footer, `Super+Right` and `Super+Left` for the next and the
previous page, and `Super+o` for the overview. `order` above has the plain keys of a page and of a remote.
`Super` with the left mouse button drags a window (only with
`--manage-windows`), and so does its title bar: a drop on another screen
moves its page there. The other keys are [those of every
look](#the-keys-and-doors-of-every-look): the settings show in the column, the
list of the launcher has the entry Chat with a helper, and a volume key
changes the volume by 5 percent: the door of the volume says it, or a notice while the column hides. The key list calls
those keys `Vol+ Vol-`, with the words "Volume up or down", and `Mute`,
"Mute sound". A binding of one key without Ctrl, Alt or Super needs the grant
`input.grab-any`, so the key list is on `Super+?`.

A program that asks for the full screen, as a video or a browser on `F11`
does, gets the whole output: the header, the footer and the column go. When
the window in use names another screen of mc, its page goes there first. The
column comes back beside the window while the chat, a question, the settings
or the full key list stands in it. The program ends the full screen, and so
does a turn of the page. A docked program fills its region.

A dialog of a program gets a page of its own with the name and the number
of the program, directly behind the page of the program, and stands in the
middle of it in its own size. One that is larger than the page fills it.
When it closes, the program shows again. A dialog can block its program, so
who goes to the page of a program from another page comes to its last dialog.
Who turned from that dialog to the program comes to the program from then on.

The default `desk` setup: the header shows the running head left, and
the clock right; the footer shows
the words of the agent left and the next entry of the agenda right (the collector fills the
content `next`; with no entry left it names the next page, `→ 2  The Morning`, and a click on it turns the page; the content `prev` at the left names the previous page, `← 1  Agenda`, and a click on it turns back; a click on the head of a page opens the page list, the overview); the right side shows the notes, which an agent fills
with `content.add`, and
the key list and the doors at its foot. The state of the voice agent and the helpers
stand at the top of that column, beside an app too. The first line of the column stays free for the state word of the host, and the helper rows are mc's own. Over an app the header ends where the column begins, also while the column is hidden, so that no word of the header lies under the column or the state word. The drawer holds nothing in `desk`; the
terminal is the scene `terminal`, `foot` in the colors of the theme, and
the preset `studio` keeps it in the drawer.
Over an app, the words of the agent move into the middle of the header.
On a narrow page the header has no room for a long word and the long
clock: the end of the line is cut. Set the rule of `time` instead of
`clock` there.

`preset` picks an arrangement of `presets`. A preset sets which regions
show in `shown` and has its own `rules`; without rules, those of the
settings apply:

| Preset | Arrangement |
|--------|-------------|
| `quiet` | only the header: the running head, the words and the state of the agent, the time |
| `desk` | the default described above |
| `studio` | an outline and the notes in the left side, a terminal in the drawer that starts at once |
| `book` | the running head and the date above, the words of the agent, the time as a folio and the state below, the notes in the margin |

```yaml
# ~/.config/chora/chora-mc.yaml
preset: desk              # desk has no rules of its own
presets: {desk: {}}       # the others name default contents
contents:                 # the map replaces the default contents
  head: {kind: head}
  clock: {kind: clock, format: '%H:%M'}
  hud: {kind: hud}
  notes: {kind: text, title: Notes}
  todo: {kind: text, title: Today}
rules:                    # the list replaces the default rules
- {content: head, region: header, slot: -1}
- {content: clock, region: header, slot: 1}
- {content: hud, region: footer, slot: -1}
- {content: todo, scenes: ['@page'], region: left}
- {content: notes, region: right}
- {kind: app, region: drawer}
```

```sh
choractl call mc content.add '{"content": "notes", "line": "Call Lena"}'
choractl call mc region.toggle '{"region": "drawer"}'
choractl call mc region.put '{"content": "notes", "region": "left"}'
```

`chora-mc --print-config` prints the default. An option that the file
leaves out takes its default. The collector
`plugins/chora-mc/collectors/agenda.sh` puts the org agenda of today into
the scene `agenda`, with `emacs --batch`: the entries with a time, and the
tasks scheduled or due today, each as a time in the margin and a text.
It leaves out overdue, upcoming and done tasks. `ORG_TODO` sets the TODO
keywords, by default `PROJ TODO NEXT WAIT | DONE KILL`.

The packages install the collectors in `/usr/share/chora/mc/collectors/`.

The other collectors in `plugins/chora-mc/collectors/` are Python 3
scripts without dependencies. They only read their sources, and a source
that is missing leaves a short note or nothing. Each takes `--print` to
show the JSON without chora:

| Collector | Fills | Sources |
|-----------|-------|---------|
| `morning.py [--agenda] [ORG_FILE...]` | the scene `morning`, and with `--agenda` the scene `agenda` as well, also without Emacs: the lead (the first task due today, else the next entry), the weather, the day, the mail, overnight and the reading list | `agenda.sh`, and without emacs a plain reader of the org files (see below); [wttr.in](https://wttr.in) for the place `MC_WEATHER` (by IP without it; `off` asks nobody), cached for an hour in `$XDG_CACHE_HOME/chora-mc`, nothing when offline; `notmuch` (unread mail in the inbox), or the Maildir or mbox file of `MC_MAIL` instead of it (without notmuch `~/Maildir`), a hint without any of them; the agents of `agent.list` that are `done`, nothing without them; the reading list `MC_READING` (default `~/Notes/reading.md`): items of markdown or org, the done ones left out |
| `system.py [--every S] [--once]` | the scene `mission`, every 5 seconds: load with a cpu sparkline of the last 12 rounds, the busy processes, the errors of the journal today, the failed units, host facts | `/proc/stat`, `/proc/meminfo`, `/proc/net/dev`, `/sys/class/thermal`, `ps`; once a minute `journalctl -p err -b --since today -o json`, `systemctl --failed` and `systemctl --user --failed` |
| `tests.py [--every S]` | the text `overlay`, the test sheet, which shows with `region.solo` or a key of its own | `gh run list` in `MC_REPO` (the repository of the script by default); gate results in `MC_GATES` (default `MC_REPO/target/gates`), one file per gate whose last `ok:`, `SKIP:` or `FAIL:` line counts; `choractl query '*'` for the nodes by owner; the memory of the chora processes |

A machine without emacs or notmuch still gets a morning page from
plain files. Without emacs, `morning.py` reads the org files itself
(the files on its command line, else `~/Notes/agenda/gtd.org`): the plain
timestamps and the `SCHEDULED` and `DEADLINE` dates of today, as
`agenda.sh` gives them, with the keywords of `#+TODO` or `ORG_TODO`. A
repeating entry shows on its own date only, and a range of dates is not
expanded; that needs Emacs. `MC_MAIL` names a Maildir (a directory) or an
mbox file: the panel shows the mails that are not read, the newest first,
by the flags of the mailbox (`S` in a Maildir, `R` in an mbox file). The
folder `demo/morning` holds such files for a demo, and `demo/morning/seed.sh DIR`
copies them with the date of today.

The session "chora (mc)" of the login screen runs them: `system.py` as
`chora-mc-system.service`, and `morning.py --agenda` at each start of mc
and every 15 minutes by `chora-mc-morning.timer`, also as the machine
wakes. The file
`~/.config/chora/mc.env` gives them their variables, one `NAME=value` per
line. The session asks for no weather until `MC_WEATHER` names a place
there. The directory `flavors/mc/` holds these units, the notices, the
assistant and X11 programs. The agents scene needs no
collector: `agent.set` and the event `voice.state` fill the panel
`agent-N` with the N-th agent (its
title in the color of its state, the sign and the state, its task and
its last words) and `band-N` below it with its voice and its start; a
scene file with more columns shows more agents.

```sh
choractl call mc agent.set '{"name": "coder", "state": "working", "task": "Runs the tests"}'
choractl call mc notify.push '{"title": "CI", "body": "dev failed", "urgency": "critical"}'
choractl call mc region.solo '{"content": "overlay", "region": "drawer"}'
```

## chora-construct (experimental)

!!! warning "Experimental"
    `chora-construct` grows along the
    [construct track](roadmap.md#track-construct) of the roadmap (D66). The
    packages install it, but its settings and files change without notice.

`chora-construct` connects with the client name `construct`. It is a
flavor: `chora -- chora-construct` starts into it, and the directory
`flavors/construct/` holds its target and its services: `chora-construct`,
`xwayland-satellite` for X11 programs, `chora-notify`, which shows the notices of the construct (a refusal, a
dead key, no room) as a card of the look, and `chora-assistant`, the voice
HUD and the chat in the construct folder, in the theme that
`look.theme` names. The first output shows
a space without a grid and without lines. In the light theme, a pale sky
lies over a floor of white polished marble with soft grey veins. In the
dark theme, a black void lies over black polished marble with faint
white veins. A crisp horizon line separates floor and sky. The floor
mirrors the sky, more at grazing angles, and a broad soft light band
glints in it and turns with the view; fine scratches catch that light,
and micro bumps bend what the floor mirrors a little. Each pane has a
soft shadow on the floor under it, and a mirror image that is sharp where
the pane meets the floor and blurs by the roughness of the polish
farther down, fading downwards and with the distance. A still view
renders nothing again. On a software renderer the floor renders at a
quarter of the output, so its scratches hardly show; on a GPU at half. A new
window becomes a pane in the view direction, at the size of the output.
A pane faces the camera where it comes and shows the window through its
node texture. It keeps that turn while you walk, so you see it at an
angle when you walk past it; a move turns it to the camera again, and a
fly-in goes in front of its face. A new pane goes ahead at `pane_distance` when it is free there.
Else it goes a little to the side, nearer or farther, but only to a spot
where its whole face shows in the view and covers no other pane. When no
spot in the view is free, it goes beside the panes in the way or, with no
room there, round the person at `pane_distance`: every window of the
construct has a place in the room. Beside another flavor, a window that
finds no room in the view becomes no pane: it waits in the
window list, and a notice says "No room in view. Tab lists the window.",
with the key that the settings name. The camera flies into the
pane of a window that the person opened, also from another program, as
with a double click on a file, so that it shows at 1:1 and
has the keyboard; the fly-out key leaves it. A window that asks for the
person on its own, as a document that is open already, moves nobody: a
notice names it, with the key that shows all windows. So does a program
whose window comes a second or more after its start, when the person
pressed something meanwhile and types into a window, is in a face or looks
at a cube that stands back. A dialog stands before
the window that opened it, at the size that it chooses, also when the view
is full. It takes the camera and the keyboard, unless the person is in
another program, a face, a list, the view of all windows or the chat,
and the camera goes into the window when it closes. A construct that
starts again, as after a crash, has the person and every window where they
were, unless it was gone for more than 10 seconds, goes back into the
window that the person was in, without a flight, and opens its cube again around the window
manager of the faces, also when that one put the windows on the screen
meanwhile. The window that
follows the splash screen of a program that the person opened takes them
as the splash did. A link that you click in one program and that opens in
another one, as in a browser that runs already, takes you into the pane of
that window. A program that asks for full screen fills
the output while the camera is in it, `state.get` says `fullscreen`, and
the pane has its size again when the program ends it. The space lies on
the screen root of the output (`screen:NAME`), not under `root`, so it
needs no camera. As the flavor, it claims the output (D55), so that new
windows come to it also when another window manager runs beside it.

The space is a 3D context of the core (D75): a group with the
`perspective` of the focal length and a camera group whose transform is
the pose. The core sorts, splits and clips the panes, and casts the ray
of the pointer. A window of the construct stands in its pane: a click on
the pane, also on a tilted one, reaches the window at the point under
the pointer, gives it the keyboard and does not move the view, and a
window that opens then takes neither, unless it is a dialog of that one; where
panes overlap, the nearer one gets the click. Each pane draws through
the effect `pane.frag`, which reads `depth` and `facing` for the haze
and the edge of the focus, so a walk updates no pane.

While the space holds no pane, the start card stands in the middle of
the output (rule 26 of the style guide): a click on its row `Terminal`
starts the terminal like `Super+t`, `All programs` starts the launcher
like `Super+space`, and `A cube of desktops` opens the cube like
`Super+c`. The card fades out when the first pane or a cylinder appears,
and the hint bar stays away while it shows.

A press on the empty space gives the keyboard back to the walk, so its
keys need no modifier. A drag there looks around. The drag grabs the
world: the scene follows the hand, so a drag to the right turns the view
to the left and a drag down tilts it up. A press that lands on the window
of a pane gives that window the keyboard and starts no look. The wheel
on the empty space or over a pane that shows the window of another
client or a plugin walks; over a window of the construct, the wheel
scrolls the window.
A walk slows down in the outer quarter of the leash radius and stops at
it. `Return` flies into the pane nearest the middle of the view, and a
click on a pane that shows the window of another client or a plugin
flies into that pane. The frame of a pane is the buffer of its window: the
pane takes the size of every new buffer, so no strip of the frame shows
beside the window. At the end of the fly-in, the window itself shows
at 1:1 pixels and takes the keyboard and the pointer. `Alt+Escape`
flies back to the pose before, turned to the pane when it does not show whole from there. `tests/gate-construct-3d.sh` checks the
direct input.

`Super+t` starts the terminal, and its window becomes a pane in the view
direction. `Super+space` starts the launcher. The launcher itself is no pane:
a layer-shell launcher such as fuzzel shows over the space, and a
launcher window that maps with the activation token of its start shows
in the middle of the output. The first other window after the launcher
becomes a pane, also beside another flavor. `Super+x` asks the window
that the person sees focused to close, as a close button does, so a
program can ask about unsaved work first: the pane with the focus ring
(the pane flown into, else the one whose window has the keyboard, else
the one under the pointer or nearest the middle of the view), and in a face of the cube the window of the face
with the keyboard. A window out of view never closes: in a face a pane
waiting beside the cube stays, and with no window focused nothing
closes. The pane goes when the window closes.
`tests/gate-construct-keys.sh` checks the three keys and
`tests/gate-construct-close.sh` the close in a face (co-75).

The elements over the space, such as the window list, follow the
[construct style guide](construct-style.md).

The settings file is `~/.config/chora/chora-construct.yaml` (D62);
`chora-construct --print-config` prints the default with comments:

| Key | Default | Meaning |
|-----|---------|---------|
| `start` | empty | the construct that the flavor starts into; empty for an empty space |
| `radius` | `6000` | the leash radius R around the start point, in logical pixels, for a construct without its own; a wider output than 1280 scales it with its width |
| `pane_distance` | `2000` | how far ahead a new pane appears, in logical pixels; a wider output than 1280 scales it with its width, so that a pane takes the same part of every view |
| `bindings` | `w a s d`, arrows, `q e`, `r f`, `h`, `Return`, `Super+t`, `Super+Return`, `Super+space`, `Super+x`, `Tab`, `Alt+Tab`, `Alt+Shift+Tab`, `Super+question`, `Super+F1`, `F1`, `Super+slash`, `Super+comma`, `Super+c`, `Super+Shift+y`, `Super+Shift+n`, `Super+w`, `Super+Ctrl+j`, `Super+Ctrl+k`, `Super+o`, `Super+a`, `Super+Shift+Escape`, `Super+Shift+e`, `Super+Print`, `Print`, `Super+Shift+Print`, `XF86AudioRaiseVolume`, `XF86AudioLowerVolume`, `XF86AudioMute`, `XF86AudioMicMute`, `XF86MonBrightnessUp`, `XF86MonBrightnessDown` | keysym name to `forward`, `back`, `left`, `right`, `turn_left`, `turn_right`, `look_up`, `look_down`, `home`, `fly_in`, `windows`, `next_window` and `previous_window` (see [the last window](#the-last-window)), `cube` (opens the cube of `cube_manager`), `cylinder` (puts a new cylinder two steps ahead, see [cube modes](cube-modes.md#cylinders)), `labels` (hides the names of the panes, or shows them again), `overview` (see [all windows at once](#all-windows-at-once)), `next_screen`, `previous_screen` and `to_next_screen` (see [more than one screen](#more-than-one-screen)) or one of the actions that every look has: `terminal`, `launcher`, `close`, `keys` (the key list), `chat` (runs `chora-chat`), `lock`, `power` (the power menu), `screenshot`, `screencast`, `settings`, `volume: up`, `volume: down`, `volume: mute`, `microphone`, `brightness: up`, or `brightness: down`, spelled as in mc; the construct does not act on `run`, `give`, `desk`, `cube` as a turn, or `drag`: such a binding is dropped with one warning that names its key, and the rest of the file loads. The names `help`, `volume_up`, `volume_down` and `mute` of earlier versions still load for one release. `F1` is bound to `keys` too: it shows the key list in the walk and while a cube stands back; in a pane or a face the construct grabs F1 only with the grant `input.grab-any`, else F1 reaches the program there, and `Super+?` or the hint `All keys` (which names the key that works) opens the list by a click. The walk keys `forward`, `back`, `left` and `right` walk in pane steps of 800 logical pixels: a tap glides one step in 320 ms; a key held down speeds up over 160 ms to one step per 400 ms and stops over 160 ms after its release, without overshoot; a key held for 5 s counts as released then, so that a lost key-up cannot walk on. A key with Ctrl, Alt or Super names them first, in that order, as in `Super+t`; with Shift, `Super+Shift+e` is tried first and then the key as the keymap shifts it, as in `Super+E`. The keys that start or close something take Super, so that text typed into the space by mistake starts nothing; a typed key that does nothing shows the notice "The keys walk here. Super+? shows them all." in the HUD, at most once in 10 seconds, in German with a German locale; a key that starts or closes something without a modifier works, but the load logs a warning |
| `terminal` | `foot -o pad=12x12` | the shell command of the key `terminal`; its window becomes a pane. `programs.terminal` of the system wins over it |
| `launcher` | `fuzzel` | the shell command of the key `launcher`; the first window that it starts becomes a pane. `fuzzel` alone is the Apps list in the glass of the theme, and the power menu is drawn the same; another command runs as it is |
| `fly_out` | `Alt+Escape` | the binding that flies out of a pane; `Alt+Esc` is the same key |
| `modifier` | `Super` | `Ctrl`, `Alt`, `Shift` or `Super`: with a drag it moves a pane, with the wheel it resizes one |
| `managers` | `xp: chora-xp`, `tiling: chora-tiling`, `mc: chora-mc --manage-windows` | the window managers of `pane.manager` and of manager panes: the client name of each and its command, which gets `--output NAME` (`chora-tiling` starts the panel and the wallpaper of its flavor, `waybar.sh` and `wallpaper.sh`, once, unless their pid files name running ones, so a tiling pane is no black screen; `--with-companions` is accepted and does nothing); the manager must connect as the client of its name within 10 s, or its pane and its output go; an empty command is an error, and a manager pane of a construct file whose name is missing here goes with one message |
| `cube_manager` | `chora-xp` | the command of the window manager of the cube of `cube.open`; it connects as the client of its program without the prefix `chora-`, `xp` for `chora-xp`; it outlives a construct that was started by hand: a construct that dies leaves it flat on the screens with every window, and a construct that starts again opens the cube around it again; the keyboard that nobody has goes to a window of the flat one after 11 seconds; under the unit `chora-construct.service` systemd ends it with the construct, so after a restart or a crash the cube is closed and its windows stand as panes in the room; an empty command is an error |
| `effects` | `[]` | `[wobbly]`: a pane of an own window bends in 3D while the modifier drags it, and shakes until it settles, within about a second; the pane bows in depth where it trails the pointer, and its hairline, its glow, its mirror image and its shadow bend and move with it; the pane label hides while a pane moves |
| `labels` | `true` | the names under the panes and the cube ([the pane label](#the-pane-label)). `false` hides them: a name shows only under the resting pointer and while a question is open. The key `Super+Shift+n`, its row in the key list and `labels.toggle` change it and save it |
| `test_accept_injected_keys` | `false` | for tests only: the bindings, the keys of the window list and its pointer presses take the input of `input.inject` as the user's (see [Injected keys](#injected-keys)) |
| `voice_hud` | `host` | `host`, the only value: the HUD host `chora-assistant`, which every flavor starts, draws the voice HUD and the questions with the folder `plugins/chora-construct/hud`, and the construct claims no indicator. `true`, `false` and `own` of an earlier version are read past, every other value is refused |
| `style` | see the file | the elements over the space: `unit`, `radius` and `glow` in logical pixels, the families `font` and `mono`, the `accent`, and per theme the colours `glass`, `edge`, `text`, `muted` and the alpha of the `glow` ([construct style guide](construct-style.md)); a colour below the contrast of rule 5 is an error |

While a cube is open, the construct grabs `Ctrl+Alt+Left` and
`Ctrl+Alt+Right`, which turn the cube by one face, and in use mode
`fly_out`, which steps back from the front face. A turn key during a
turn queues one more turn. In navigate mode `Return` steps in again,
`Escape` closes the cube, and `F1` shows the keys ([cube modes](cube-modes.md)). In use mode the keys of the walk
do nothing, so that the face stays at 1:1; `terminal`, `launcher`,
`windows` and `keys` still work. A binding that another client holds is
logged, and the chips still work. In navigate mode the edge of the face
under the pointer is lit, a click on a face steps into it, and a drag on
a face turns the cube, a quarter turn for the width of the view, and a drag on
a window that floats in front of the face pulls the window out; an injected move or release during a press does nothing outside a
test session. With `fly_out: Escape` and the grant `input.grab-any`,
`Escape` alone steps back. While the window switcher of xp shows on a face,
the construct gives `fly_out` up, so that `Alt+Escape` cancels the
switcher; xp tells it with the event `xp.switcher`.

While the camera is in a pane, the window has the keyboard, so `fly_out`
is a grab. A grab needs Ctrl, Alt or Super (D45). `Escape` alone works
after `choractl grant construct input.grab-any`; then the program in the
pane never gets `Escape`. `tests/gate-construct-k1.sh` checks the step.

With `modifier: Super`, no `Super` chord that the construct does not bind
reaches a window while the camera is in a pane, or while a click on a
pane in the walk gave its window the keyboard, as under `chora-tiling`
(see its paragraph above): the construct grabs `Super+KEY`,
`Super+Shift+KEY` and `Super+Ctrl+KEY` for the same keys, the list of
`chora_kit::swallow`, and swallows the ones that no binding uses, so
`Super+q` types no `q` in a terminal and `Super+Tab` sends no Tab. The
bindings with a modifier keep their actions there, `Super+F1` among them,
which shows the key list also on a face of the cube. Plain keys reach the
window. On a face of a cube the construct swallows nothing: the window
manager of the faces owns its windows and the chords for them, as the
construct does in a pane. A chord that nobody grabs but `Super` pressed and
let go still opens the Start menu of xp. With `modifier: Alt` nothing is
swallowed, in a pane as under `chora-tiling`.
`tests/gate-construct-keys.sh` (pane), `tests/gate-construct-keys-persona.sh`
(a pane clicked in the walk) and `tests/gate-construct-cube.sh` (face)
check it.

The key of the setting `modifier` with a drag on a pane moves the pane.
So does a plain drag on its name.
It moves sideways along its face, and away or nearer as the pointer goes
up or down. As the flavor, the construct grabs this drag, so it reaches
no window; without the grab, which another client may hold, a press with
the key on a window of the construct reaches the window. The same key
with the wheel over a pane that shows the window of another client or a
plugin resizes it; over a window of the construct the wheel goes to the
window, since the core grabs no wheel. A window
of the flavor gets the new size, so that it stays at 1:1. Other panes
stretch. The default `Super` is the drag modifier of tiling and chora-xp.

The flavor grabs the modifier with the left button, so that it shares
the binding with the window managers on other outputs (D55). A drop of
a window pane hands the window over:

- On a plugin pane, for example an mc scene, the window goes to that
  plugin. mc shows it as a scene of its own.
- Off the output of the construct, the window goes to the window
  manager whose claim holds the drop point. The pane goes back to where
  it was if no window manager is there.
- On empty space, the pane only moves.

A window of another client, which the window list took as a pane, goes
back to its owner on such a drop. If the target refuses the window, the
pane stays. An overlay does not hand over windows.
`tests/gate-construct-windows.sh` checks the drops.

### More than one screen

The construct works through one camera. Its screen has the capsule, the
hints, the key list and the windows themselves. On each other screen a
camera rests and shows the same room from its own place, a step back from
the start, with a live picture of every pane, face and card, and the names
of the panes. A still room draws no frame.

A click on the other screen makes it the screen in use: the bar comes
along, and the camera of the screen that you leave stays where it stands.
The window of a clicked picture gets the keyboard. The program does not
get that first click, because a picture takes no input: a window is one
node of the core and can be used in one room only. `Super+Ctrl+j` and
`Super+Ctrl+k` go to the next and the previous screen, and `Super+o`
takes the window in use, or the marked one, to the next screen and flies
into it there. The core gives these keys to the construct, and the key
list names them, only while there is a second screen.

A window in full view stays in full view when you go to another screen.
It is the window itself there, no picture: it takes the first click, the
wheel and the keys, so you can work in a window on each screen. The room
shows a picture in its place meanwhile. A flight into that picture takes
the window to your screen, and the camera that was in it steps back;
`Alt+Tab` to such a window goes to its screen. A window that filled a
screen of another size gets the size of the screen where you enter it. A
program that asks for full screen fills the screen that shows it. When the
window in use names another screen for it, as a film or a presentation does,
it goes there with you, and the window that you were in as it opened stays
in full view on your screen.

A change of the screen waits until the camera rests: a flight and a turn
of the cube end first, and the camera steps out of a face, and out of a
window that it entered from one. The view of all windows ends, as with its
key. An open list closes. While you hold a pane, the space or the cube, nothing changes.

A screen that another window manager claims stays with that one, also when
it starts after the construct; the room comes to the screen when that one
goes. When a screen goes, its camera keeps its place until the screen
comes back. When it is the screen that the construct works on, the camera
of the person moves to another one with all that it shows, and the window
that was in full view there stands in the room again. A construct that
starts again works on the screen that it had in use. An overlay takes one screen and leaves the others alone.

### Constructs

A construct is a file `~/.config/chora/constructs/NAME.yaml` with the
start pose of the camera, the leash radius R and the panes. A pane has a
`kind`, its content and its pose. A program pane has a shell `command`,
which starts with `choractl run`. A plugin pane has a `plugin`, the client
name, and a `scene`. It shows the node that the plugin tags
`meta:pane=SCENE` through its node texture, for example the page of an mc
scene. A manager pane has a `manager`, a key of the setting `managers`:
the construct starts that window manager on a virtual output of the
`size` of the pane and shows the output in the pane. A note pane has a
`title` and a `text`, as `pane.note` takes them. The pose is `at`, the centre on the ground as `[x, z]`, `yaw`,
the turn of its face in radians (0 faces along +z), and `size`, in
logical pixels. Without `at`, the pane goes ahead of the camera; without
`yaw`, it faces the camera where it comes; without `size`, a program
pane has the size of the output and a plugin pane the size of the node.

```yaml
camera: {x: 0, z: 0, yaw: 0, pitch: 0}
radius: 5000
panes:
- kind: program
  command: foot
  at: [-650, 2000]
  yaw: 0.3
  size: [1000, 640]
- kind: plugin
  plugin: mc
  scene: mission
  at: [700, 2200]
- kind: manager
  manager: tiling
  size: [1024, 768]
```

A cylinder of the list `cylinders` has a `name`, the centre `at`, the
number of its `seats`, 3 to 12, and `yaw`, the direction from the centre
to seat 0 in radians. A pane with a `seat` stands on it instead of at an
`at`; its `size` is the size that it has off the cylinder:

```yaml
cylinders:
- name: cylinder
  at: [0, 2800]
  yaw: 0
  seats: 8
panes:
- kind: note
  title: One scene
  text: Every window and shape is a node of one scene.
  seat: {cylinder: cylinder, seat: 2}
```

A file in this directory is the user's own, as an mc scene file is: its
program panes start without a question. So `construct.load` and
`construct.save` are privileged. The flavor starts into the construct of
the setting `start`. A plugin pane whose node is missing, for example
because mc starts later, waits and shows when the node comes.

With `--overlay`, `chora-construct` runs beside another flavor, such as
tiling or mc, and shows nothing until `construct.load`. Then the space
covers the first output from its screen root and takes the keyboard. No
camera changes hands: D40 lets only the admin socket or a reset take a
camera from its owner, and the screen root needs none. Its program panes
show the windows that the other flavor takes; a fly-in asks that flavor
for the keyboard with `focus` (`node.requested`, D31). A click on the
space takes the keyboard back. `construct.leave` removes the space and
gives the keyboard back; the programs of the construct keep running as
windows of the other flavor.

| Method | Parameters |
|--------|------------|
| `construct.load` | privileged. `name`: loads the file and starts its programs. An overlay takes the output; the flavor keeps its windows as panes. The panes of the construct before go, its open windows stay. Answers as `construct.list` |
| `construct.save` | privileged. `name`: writes the camera, R, the panes and the cylinders with who sits on them; not the cube. A window that the construct did not start has no command and stays out |
| `construct.list` | none; answers `constructs`, the `current` one, `overlay`, `shown`, the `camera` pose (`x`, `z`, `yaw`, `pitch`, and `y`, its height over the walk, while it sees [all windows at once](#all-windows-at-once)), the `panes` with `name`, `kind`, content, `at`, `yaw` and `size`, the `cylinders`, and the panes that still wait |
| `construct.leave` | none; an overlay gives the output and the keyboard back. The flavor refuses it |
| `pane.move` | `name`, and `right` and `ahead`: an offset in logical pixels as the camera looks, which adds to the place; inside the leash. The pane then faces the camera; answers the new `at` |
| `pane.resize` | `name` and `scale`, for example 1.25 |
| `pane.manager` | privileged. `manager`, a key of the setting `managers`, and `size`, `[width, height]` in logical pixels, 1024 x 768 by default and at most the view: adds a virtual output of that size, starts the window manager on it as a child with `--output NAME`, and shows the output in a pane ahead. The pane passes the pointer into the output at any place and turn (D69), so the windows of the manager take clicks; the modifier with a drag moves the pane. One pane per manager: refused while a client of that name runs, in a pane, on the cube or by itself. While the construct has the keyboard, a new window under the pane goes to its manager; while a window in a pane has it, to the manager of that window (D55). A manager that ends, or does not connect within 10 s, takes its pane and its output with it; `pane.remove` ends it, and the child gets `SIGTERM` when the construct ends. The windows on the output then go back to the window manager that gave them, else to a screen (D69). Answers the `name` of the pane and its `output`. `tests/gate-construct-wm-pane.sh` checks it |
| `pane.remove` | privileged. `name`; the window of the pane gets a close request, through its owner |
| `labels.toggle` | hides the names under the panes, or shows them again, and saves the choice in `labels`; answers `shown` |
| `pane.fly` | `name`: flies into the pane; `ms` (optional): the time of the flight in milliseconds |
| `cube.open` | privileged. `faces`, 1 to 4, 4 by default; `back`, false by default, opens the cube standing back beside the panes, as the key `cube` does, and the camera stays; no params at all take the defaults: adds that many virtual outputs of the size and scale of the view, starts `cube_manager` on them as a child with `--output NAME` for each, and shows each output on a face of a cube ahead; the camera levels, and without `back` the front face shows its output at 1:1 pixels. A face passes the pointer into its output while the cube rests (D69), and hides while it looks away. The cube goes when the window manager ends after it connected. A window manager that exits or does not connect within 10 s leaves the cube open: its faces show a card that says what failed, and a click on the face, `Return` or the hint `Try again` starts it again (see [cube modes](cube-modes.md#starting-and-failed-faces)). Refused while a cube is open or the client of `cube_manager` runs. Answers the `outputs` in face order |
| `cube.turn` | `by`: turns the cube by quarter turns, positive to the right, or `to`: to a face, the short way; in `ms` milliseconds, 360 a quarter turn by default, eased out; a half turn always goes the same way; ignored while a turn runs. The cube steps back during a turn, so that its edge stays in view. While the cube turns or stands back, each window on a face floats in front of it on a plane of its own, the higher ones of the stack farther, up to 160 px: the construct asks the window manager with `windows.float` (`chora_kit::float`), which hides the windows in the output for that time, and reads each window as a node texture. Only the faces that show float. At rest in use mode the windows are in the face again, with exact pixels and input. The planes of a face go only after the window manager answered that its windows show again; it has 400 ms for an answer, and the construct asks again every 500 ms. A face whose planes the core refuses or leaves out of a frame lands at once and stays flat until the cube rests. A window manager without `windows.float` keeps its windows flat. Answers whether the cube took the turn: `false` when the turn is ignored, because one runs or `to` names the front face |
| `cube.list` | none; answers the faces with their output, manager and health, the front face, whether the cube turns and the mode, as the cube role of the [API](api.md#plugin-methods) says; no faces without a cube |
| `cube.pull` | `surface`: the window on a face of the cube becomes a pane in the space, where the camera stays; it goes back to the window manager of the faces when the pane or the construct goes. Answers `{pane}`, the name of the new pane, which `pane.remove` takes. Refused for a window that is not on a face, and while no cube is open |
| `view.step_back` | none; with a cube open, stands back from the front face into navigate mode ([cube modes](cube-modes.md)): the cube shows whole, no face takes the pointer, and the hints `Turn left`, `Step in` and `Turn right` show at the bottom centre. The method leaves the keyboard where it is; the key and the chip of a person move it to the construct. From inside a pane, the camera flies out first. Answers the `mode`, `use` or `navigate`. Refused without a cube |
| `view.step_in` | none; steps into the front face, into use mode: the camera goes back to where the face shows at 1:1, and the face takes the pointer. When the person steps in, by `Return`, a click or a chip, the window that had the keyboard before the person stepped back gets it again, if its face is at the front again, else the look of the face takes it at the end of the flight; the method moves no keyboard. Answers the `mode`. Refused without a cube |
| `geometry.spawn` | `shape`: `cylinder`, and `slots`, 3 to 12, 8 by default: puts a new cylinder of that many seats two steps ahead of the person (D76), or at the nearest free place around them, and the camera turns to it. Each seat is a card, `construct-cylinder-NAME-N`, which says `Drop a window here` while it is free; a click on it turns the seat to the front. The person steps out of a pane or back from a face first. Refused when there is no room. Answers `name` and `slots`. `construct.list` lists the `cylinders` with `name`, `at`, `seats` (the name of the pane on each, or null), the `front` seat and whether it is `turning` |
| `geometry.seat` | `pane`, and optionally `name`, a cylinder, by default the one that the person looks at: the pane glides to the free seat nearest the front, which turns to the person. A window is asked for the size of the seat; any other pane fits whole on it. Answers `name` and `seat` |
| `geometry.turn` | `by`: turns a cylinder by that many seats, positive to the right; optionally its `name` |
| `geometry.despawn` | optionally `name`: the cylinder fades out, and its panes stay in the space |
| `pane.note` | `title`, up to 120 characters, and optionally `text`, up to 1200, and `onto`, the name of a cylinder: adds a pane of the construct with that title and text, in view or on the next free seat of that cylinder. The words are the text nodes `construct-words-NAME-title` and `construct-words-NAME-text`. Answers `name`, and `seat` |
| `cube.close` | none; ends the window manager of the cube, and removes its outputs and faces. A construct that starts again while the window manager of its cube still runs, which it does not under the unit `chora-construct.service` (see `cube_manager`), opens the cube on the outputs that it left, and the windows go back to their faces; within 10 seconds the cube stands where it stood, with the same face at the front, and the person is before it or in it as they were, and so is the keyboard; else it removes those outputs |
| `camera.glide` | `x`, `z`, `yaw`, and optionally `pitch` and `ms`: flies the camera to that pose in `ms` milliseconds, slow at its start and at its end; the place stays inside the leash; refused while the camera is in a pane |
| `settings.toggle` | none; shows or hides the settings of every look on a glass card, as the key `settings` does, and answers `shown` |
| `help.toggle` | none; shows or hides the help panel, as the key `help` does, and answers `shown` |
| `clock.step` | `ms`, and optionally `hold` for a take of several recordings: stops the clock of the glide and the wobble at that time of a recording, and draws one frame; `null` lets it run again; privileged; `choractl record` calls it (see [Recording](api.md#recording)) |
| `starts_here` | `token`, the activation token of a start: not for use by hand, the program list calls it, so that the construct knows how long the window with that token took |
| `window.list` | none; answers all `windows` with `name`, `surface`, `owner` and `pane`: `shown`, `behind`, `far`, `aside` (also when only its back is ahead, which is not drawn), `covered` or `none` |
| `window.show` | `name`, a label or a surface of `window.list`: flies to the pane of the window; a window without a pane becomes one first |
| `window.give` | privileged. `surface`, and `to`, a window manager such as tiling or mc: gives an own window to `to` (D55), and answers with its id; its pane goes |

The name of a pane is a short label for voice: the app id or the title of
the window, or the scene of a plugin pane, with `-2`, `-3` for a second
and a third. `tests/gate-construct-k2a.sh` checks the step.

### Window managers in panes

chora runs nested as a Wayland client. So a window manager, or a whole
flavor, shows in a program pane: the command `chora -- chora-tiling` or
`chora -- chora-xp --theme flavors/xp/theme` starts a nested chora. It
opens its own window, and that window becomes a pane. The nested chora
takes the next free Wayland socket (`wayland-2`, `wayland-3` ...) and its
own IPC socket next to it. It gives its window manager its own
`WAYLAND_DISPLAY` and `CHORA_SOCKET`, so the variables of the outer
session do not reach it. A fly-in gives the nested session the keyboard;
the programs that its window manager shows get the keys.

The title of the nested window is `chora: <program> (<socket>)`, such as
`chora: chora-tiling (wayland-2)`. A window belongs to one session and
never moves to another; to open a program in a nested session, start it
with that `WAYLAND_DISPLAY`.

```yaml
radius: 5000
panes:
- kind: program
  command: chora -- chora-tiling
  at: [-700, 2000]
  size: [1280, 800]
- kind: program
  command: chora -- chora-xp --theme /usr/share/chora/flavors/xp/theme
  at: [700, 2200]
  size: [1280, 800]
```

The nested session translates the keys with the keymap of the outer
session (#12). The pane takes the title of the window.
`tests/gate-construct-nested.sh` checks that a nested
tiling and a nested chora-xp become panes, and that typed text reaches a
terminal inside them.

### The help panel

`Super+?`, the key `help`, shows the help over a scrim: a glass panel at the
top centre, 880 wide in two columns, with the keys that work now in
groups: Walk, Panes, Cube while a cube is open, and the groups that
every look shares (Helper and chat, Give a window, Everywhere). The
columns are cut between groups where the taller one is the least tall.
Everywhere names `Super+Space`, `Super+?`, `Super+Shift+Escape`,
`Super+Shift+e`, `Super+Print`, `Print` and the three volume keys, and Helper and
chat names `Super+a`. Each key is a keycap. The keys come from the
settings, so a change, for example `modifier: Alt`, shows at once, and a
key that is not bound has no row. The row of `Super+?` stands in Everywhere; `Super+F1` and `Super+/` are silent aliases. Typing searches the words and the key
names: the panel is then 560 wide in one column, the found words are
marked, `Up` and `Down` move the chosen row, and the footer counts the
keys that match. `Escape` clears the search, then hides the help; its own
key hides it at once. Opened while the window of a pane has the keyboard, it lists
only the keys that work there, the chords with a modifier and the media
keys, and not the keys of the walk or of the cube, which type into the
window; closing it gives that window the keyboard back. While it shows,
the keys search and do not walk. The
voice agent shows it with the method `help.toggle`.

### Context hints

At the bottom centre a glass capsule shows the hints that apply, at
most six, each the keycaps of a key and a word: walking, for 6 seconds
after the start, a fly-out and the close of the cube, `W A S D Walk`,
`Return Fly in` while a pane is ahead, `Tab Windows` from two windows, `Super C Cube`
while the window of a pane has the keyboard and no cube is open (the way
to a face, as after `Alt+Escape` out of a pane; docs/cube-modes.md),
`Super T Terminal` and `Super F1 All keys`; while a window that a click
gave the keyboard has it where its pane stands, as long as it has it,
`Alt Esc Walk`, `Fly in`, `Super X Close`, `Super Alt 2 Into face` and
`Super F1 All keys`; in a
pane or a face of the cube, `Alt Esc Step back` and `Super F1 All keys`,
for 3 seconds from the start of the fly-in, then as the resting chip
in the lifted glass, so a click always finds the way out and the key
list (co-42, co-76). The hints of the walk stay longer after a window of
the construct closed, and after typed letters, while a pane is ahead: a
person may mean to type into a window. They stay until the person clicks,
walks with an arrow or a held key, or goes into a window. The other sets:
stood back from a cube, `Ctrl Alt ← Turn left`, `Return Step in` and
`Turn right Ctrl Alt →`, whose hints are the chips of the cube, and
`Esc Close`; and while all windows show at once, `Return Fly in`,
`Tab Next window`, `Esc Back` and `Super F1 All keys`. The
keys of the hints are those of the settings. A click on a hint
does its act: the capsule lets a click through, and the node of each
hint takes it. The hints hide while the window list or the help shows, a
question waits or a pane moves.

A program that the person starts, with `Super+t` or a click on the start
card, opens flown in: its pane shows at 1:1 with the keyboard, and typed
keys reach it during the fly-in too. `Alt+Escape` steps back at any time
of the fly-in. `Super+t` in a pane steps back, opens a second terminal
right of the first, where the whole pane shows, and flies into it over 380 ms;
the keys that start a terminal and the keys of every look, below, are
always grabbed. A terminal that `Super+t` starts from the walk
while a pane stands opens beside the panes, where it shows whole.

### Notices

The construct draws no notice of its own. A notice of the construct, for a
typed key that does nothing, a window with no room in view, a key that did
not start its program or a give key that gives nothing ("No window to
give."), is a call of
`notify.show` of `chora-notify` for 4 seconds, in the card that
`chora-notify` draws; a new notice replaces the one that still shows.
Without `chora-notify`, the person gets none and the construct logs it
once per notice. A refused give
names the window manager by its display name (`XP`, `Tiling`, `Media
center`, `Construct`) and the reason, as in `Tiling did not take the
window: it is not running.`; the German words are `Tiling hat das
Fenster nicht genommen: es läuft nicht.`.

### The keys and doors of every look

The keys `Super+Alt+1` to `Super+Alt+4` give the focused window to tiling,
xp, mc and construct (D55), whoever owns it, with no line in a settings
file. The window manager that started first holds them, and the next one takes
them when it leaves.

Every look has the same keys: `Super+?` shows the key list (`Super+F1`
and `Super+/` are silent aliases), `Super+Space` starts the launcher, `Super+a` opens
the chat with a helper (it runs `chora-chat`), `Super+Shift+Escape`
locks the screen, `Super+comma` shows the
[settings](#the-settings-on-the-screen), `Super+Shift+e` opens the power menu
(Lock, Log out, Restart, Shut down), `Print` or `Super+Print` takes a screenshot,
`Super+Shift+Print` stops a screencast or asks a helper to record one, and
`XF86AudioRaiseVolume`, `XF86AudioLowerVolume` and `XF86AudioMute`
change the volume. The key list of every look shows these three keys as
the caps `Vol+`, `Vol-` and `Mute` (the rule of `chora_kit::glass::cap`)
with the words "Volume up", "Volume down" and "Mute sound", mc the first two in
one row. `XF86AudioMicMute` (`microphone`) switches the microphone of the
machine off for every program, and the voice agent with it, so that the bar and
the chat say so; the next press switches both on again, but not a helper that
was off before. A click on the mark of the helper stops only the helper; the
click that lets it listen again also switches the microphone of the machine on.
`XF86MonBrightnessUp` and `XF86MonBrightnessDown` (`{brightness: up}`,
`{brightness: down}`) change the brightness of the screen of a laptop by 5 %,
below 5 % by 1 %, never to dark, through logind. Each shows a notice for 1.5
seconds that the next press replaces. The keyboard shows what the brightness keys do, so
no key list names them; another key that is bound to the same action has its row.
`F1` alone reaches the program; the construct binds it too, for the walk.
The power menu, the lock and the screenshot are the scripts of
`flavors/shared`, and the launcher lists the entries of that folder,
among them Chat with a helper. These keys are grabs, so they work
whatever has the keyboard: the walk, a pane, the launcher or the chat. The
key list and the settings show over a pane that the person is in, and its
window gets the keyboard back when they close. One overlay shows at a
time in every look: the launcher, the power menu, the key list, the
settings and the window list each close the one that shows, and the key
of the launcher closes an open launcher. In tiling, mc and the
construct a click beside the launcher or the power menu closes it and does
nothing else; only the bar of tiling works on. The chat closes them as it
opens, and the launcher and the power menu show beside an open chat and
beside the column of mc. A script or program that does not start gives a notice.

Each key has a door that a click works. One glass capsule in the top
left corner, 32 from the edges, shows the clock (`HH:MM`, local time,
drawn again each minute) and the words `Programs`, `All windows`, `Keys`,
`Lock`, `Power`, `Screenshot`, `Volume 50%` and `Helper`, in German
`Programme`, `Alle Fenster`, `Tasten`, `Sperren`, `Ausschalten`, `Bildschirmfoto`,
`Lautstärke 50%` and `Helfer`. The words are plain text without button chrome; the pointer over a
word shows the hover fill. A click does what the key does, and a click
on the volume word opens the settings with the row of the sound marked.
The capsule shows in the walk. It hides in a
pane, whose window gets every click, and while the key list or the
window list shows; the keys work there too. The word `Helper` opens
the chat, as `Super+a` does. While the HUD host runs, that word is the
one of the helper with its state, `atlas · idle`, or `atlas · listening`
while the microphone is open, or `No helper`. The island of the HUD host
at the top right shows only with a sentence, a question or the muted mic,
and a click on it opens the chat too.

### The last window

`Alt+Tab` goes to the window that had the keyboard before this one, and
`Alt+Tab` again, after Alt went up, comes back. With Alt held each Tab
goes one window further back, and `Alt+Shift+Tab` one forward. From a
window that fills the view the camera flies to the other one. Who
stands in the room and types into a window stays there when the other
window is in sight: only the keyboard moves. Who is in no window
flies to the last one. In a face of the cube the key opens the switcher of the
window manager of the face, through its method `switch`.

The window list (`Tab`) marks the window before the last one, so `Tab`
and `Return` go back too. A letter typed while the camera still flies
to a window walks nowhere.

### All windows at once

`Super+w` and the word `All windows` in the top left corner show every
window, the cube and the cylinders at once: the camera steps back, rises
and looks down as far as it takes, and turns only when that hides fewer
windows. The room does not move. Each window has its name under it, larger
than on the walk and also while the names are hidden.

`Tab` and the arrows mark the next window, and `Return` flies into the
marked one. A click on a window flies into it, and one on a face of the
cube steps into that face. `Escape`, `Super+w` or `All windows` go back to
where the person was: the place in the walk, the window with its keyboard,
or the face. The step out of a window that was chosen here goes to that
place too. The keys of the walk do nothing here. A window that shows its
back to the camera shows mirrored, since a window never turns on its own.

### The pane label

The pane label is the title of the window of the pane. While the title
is empty or only names the program, as `foot` does, the terminal that
the construct started is `Terminal`, and any other program is its app id
as a name, such as `Gedit` for `org.gnome.gedit`; the app id itself is
never the label. The label changes when the title does, fades out over
120 ms with its pane, and does not show in use mode.

Each pane that shows has its name under it, one line of bare text at most
320 wide. The name of the pane ahead, or of the pane where the pointer last
pressed or let go, is the strongest. A name that has no room beside a
nearer pane, the cube, a cylinder or another name hides. `Super+Shift+n`
hides all names, or shows them again, and so does a click on that row of
the key list; the choice is saved (`labels`). While they are hidden, the
name of a pane shows once the pointer rests on it for 400 ms, and all of
them show while a question is open.

A pane whose window has no first buffer yet is clear: it has its place
and takes the keyboard, and it fades in over 160 ms from the first buffer, so that the
pane never shows a grey slab.

### The window list

In the construct, every window is a pane. `Tab`, the key `windows`,
opens the window list over a scrim: a glass panel at the top centre, 560
wide, with a search line and the count of the windows. A row shows a
window by its title, with a thumbnail while its pane shows, else its
first letter, and where it is, also far away or past the edge of the
screen: ahead, left, right, behind you, on the
cube or not in view (covered by the
front face of a cube in use mode, or a window without a pane). Typing
filters the rows by title and name; a search without a hit says "No window found". `Up` and `Down` move the selection,
and `Return` or a click chooses. A choice flies to the pane. A window of
another client, such as tiling, xp or mc, first becomes a pane at its
own size. `Escape` clears the search, then closes the list; `Tab` closes
it. `Super+Alt+1` to `Super+Alt+4` give the chosen window to tiling, xp,
mc or construct.

Outside the list, the [give keys](#the-keys-and-doors-of-every-look) give the
focused window, also the window of the pane that the camera flew into; with no
focused window, the window of the pane ahead. A give that does not happen
shows a notice. The construct grabs the keys while a flavor shows, and gives a
window of another window manager through its owner.

A load never makes panes for the windows of other clients: they become
panes only from the list or by `window.show`. Such a pane shows the
window only through its node texture, and the keyboard goes to it
through its owner (`node.requested`, D31). The construct changes no prop
of such a window, so the owner has it back in full when the pane goes,
when the construct leaves or loads another construct, and when the
construct ends or crashes. `pane.remove` and `Super+x` give such a window back
without a close request. `construct.leave` also gives the keyboard back
to the window that had it before the load. The windows that an overlay
starts belong to the other flavor from the start and stay there. A
window that another window manager gives to the construct (`remove` with
`to`, D55) becomes a pane in the view direction; on a leave or a crash
the core frees it again, and a window manager takes it.

The construct works with any window manager; the construct changes only
what it gives back. `tests/gate-construct-windows.sh` checks the list,
the hand-over over tiling, xp and mc, and that no window gets lost when
a pane goes in any way.

### The voice HUD

The HUD host `chora-assistant` is the only presenter of the voice agent
([voice](voice.md), section 10) in the construct: it draws the voice HUD
and the questions with the folder `plugins/chora-construct/hud` ([HUD
folders](hud.md)). The construct draws neither and claims no indicator;
an open question of the agent (`voice.confirm`) only hides its hints.

Only the clients of the security setting `indicator_clients` of the voice
agent, by default `assistant`, `construct` and `mc`, may claim its indicator
and answer its questions ([voice](voice.md), section 5). To let another HUD
answer, add its name to `indicator_clients` with `choractl call voice
settings.set` and press the yes key of `confirm_keys` when the agent asks, or
edit `~/.config/chora/chora-voice.yaml` and restart the agent.

The focused pane is the one that the camera flew into, else the one
where the pointer last pressed or let go, else the pane ahead. It shows
clear, without the fog of its distance, with an accent hairline and a soft glow under it.
Round the pane ahead, which has no keyboard, the hairline is quieter.

The glow of the panels is one shader, `glass.frag`. When the watchdog
takes the shaders (`effects.dropped`), the panels and their labels stay,
plain, until the settings change; so do the windows and the desktops of
the cube, on an empty floor without images. `tests/gate-construct-hud.sh` checks
the list, the labels, the notices and the help in both themes.

## chora-notify

`chora-notify` is the notification server of the freedesktop specification
(`org.freedesktop.Notifications` on the session bus), so that `notify-send`
and programs show their notifications. It is a block of the XP split (D73)
and connects with the client name `notify`. It exports the methods of its
settings, `state.get`, `clock.step`, and `notify.show`, `notify.close`,
`notify.press` and `notify.print`.

| Option | Default | Meaning |
|--------|---------|---------|
| `--assets DIR` | `CHORA_NOTIFY_ASSETS`, else `/usr/share/chora/notify/assets`, else `plugins/chora-notify/assets` of the source tree when the binary runs from `target/<profile>/` | the asset folder until the HUD host names a look |
| `--look NAME=DIR` | `/usr/share/chora/notify/looks/NAME` or `/usr/share/chora/flavors/NAME/assets/notify`, else the same in the source tree | the asset folder of a look, `NAME-dark` for its dark theme; repeatable |
| `--config FILE` | `chora/chora-notify.yaml` in `$XDG_CONFIG_HOME` | the settings file |

The cards wear the look on the screen: the HUD host names it in the event
`assistant.look {folder, dark}`, when it changes and when `chora-notify`
starts. A look without a folder leaves the cards as they are.

When `chora-notify` dies while cards show, the next one removes them. It
shows a notice without an end again under its old id, so that a sender can
still close it.

`plugins/chora-notify/notify.yaml` of the source tree is the default and
lists every option. The settings file works as that of
[chora-tiling](#chora-tiling): `settings.set` writes it again without its
comments, and edits by hand apply with `settings.reload` or at the next start.

| Option | Default | Meaning |
|--------|---------|---------|
| `position` | `null` | the corner of the card, on the output that the person works on when the notice comes, where it stays: `top_left`, `top_right`, `bottom_left` or `bottom_right`; `null`: the corner of the look, the top right in the construct and the bottom right in the others |
| `shortest` | `10` | the shortest time that a notification shows, in seconds, at least 1 |
| `longest` | `30` | the longest time, not less than `shortest` |

Each notification shows as a card in the corner: a rounded rectangle
with a border, the icon of the notification, a bold title, the text
wrapped at 300 pixels, wider for text over 11 pixels, and a close button. An
icon that the client names by its path is a PNG of at most 512 KiB and 512
pixels on a side; else the theme icon with that name shows, or none. One card shows at a time, and the others wait their turn. A
card closes after its time: the shortest time by default, a time of the
client between the shortest and the longest time, and never for a time
of 0, until a click. A critical notification without a time of the client
stays until a click too. It has the next turn, for the shortest time while
others wait, and comes back after them. While the session is locked the
time stands, and it starts in full at the unlock. The time that a plugin names in `notify.show` is
kept as it is, and that card shows at once: it answers what you just
did, such as a key for the volume. Such a card ends the one before it with
the same title, as of the screenshot before. A card that ends by itself shows
before one that stays until a click, which comes back after it. A click
on the close button dismisses the card; a
click on the card invokes the action `default` of the notification, if
it has one, and dismisses it too. If another server, such as GNOME
Shell or mako, owns the name on the bus, `chora-notify` logs the owner
and never takes the name from it; it keeps serving `notify.show` and
`notify.close`, so the notices of the plugins still show as cards, while
the clients of the bus reach the other server. Without a session bus it
does the same. A second `chora-notify` in a session where the first owns
the bus name and the client name `notify` logs the owner and ends with
status 0, so that its unit does not restart it.

A card never covers the open chat of the HUD host. The host names the
box of its open chat in the event `assistant.chat {open, name, output,
rect}` (`rect` is `[x, y, width, height]` on the output, `null` while the
chat is closed). While that box is on the output of the card and the card
would cover it, the card moves along the edge of its corner to the side
of the chat toward the middle of the output, `margin` away from it; when
the chat closes, the card goes back to its corner. `chora-notify` emits
`notify.ready` once it listens, and the host then says `assistant.chat`
of an open chat again, so a server that starts later steps aside too. The
card keeps clear of the card of a question in the same way, whose box the
host names in `assistant.question {open, output, rect}` each time it comes,
moves or goes.
`state.get` of `notify` lists the box of the card on its output as `rect`
in `shown`, and the box of the chat that it keeps clear as `chat`.

The look of the card comes from the asset folder. A folder replaces the
neutral one and does not merge with it. A missing or broken file stops the
start with an error that names it. The folder holds:

| File | Content |
|------|---------|
| `values.yaml` | `font`, the base font family (`sans-serif` is the family of the system); `corner`, where the card shows while `position` is `null`; `margin`, the distance of the card from its corner, 16 and 16 when left out; `pad`, the space at the sides of the text and above it; `glass`, `light` or `dark` for a card in the glass of the construct, of whose `card` only `text`, `radius` and `size` count; `least`, the least width of the card in hundredths of the output, 0 for none; `card`, with `fill`, `border` and `text` as red, green and blue, `radius`, `size`, the text size in pixels, 14 to 48 (a value outside is set to the nearest end and logged; left out, the small text of the host), and `tail`, `tail_base` and `tail_inset` for a tail below the card, which `tail: 0` leaves out; a key that the file leaves out takes the neutral value |
| `close.svg`, `close-hover.svg` | the close button, 14 by 14 pixels, normal and under the pointer |
| `fonts/` | font files, optional |

`plugins/chora-notify/assets` is the neutral folder, a flat card without a
tail. `flavors/xp/assets/notify` is the balloon of XP.

A view that has a place for the notices in its own page prints them there:
it calls `notify.print` and hears them as `notify.changed`, and no card shows
while its look is on the screen. `chora-mc` does so with its margin column.
While its chat is open it shows only their number and `Show`, and the time of a
notice starts when you see it.

## chora-effects

`chora-effects` runs effects on the windows of the scene. It connects with
the client name `effects` and is off by default: no flavor starts it, and
`burn` refuses until the setting `enabled` is `true`. The first effect is
the burn: every window burns to ashes over its place, on a snapshot of it.

| Option | Default | Meaning |
|--------|---------|---------|
| `--config FILE` | `chora/chora-effects.yaml` in `$XDG_CONFIG_HOME` | the settings file |

| Setting | Default | Meaning |
|---------|---------|---------|
| `enabled` | `false` | whether the effects run |
| `duration_ms` | `1800` | how long a burn lasts when the call names no time, from 100 to 60000 |

`plugins/chora-effects/effects.yaml` lists every setting. `settings.set`
changes them at once, for example
`choractl call effects settings.set '{"enabled": true}'`.

| Method | Parameters | Result |
|--------|------------|--------|
| `burn` | `all`: burn every visible window; `windows`: node ids to burn; `after`: `hide` (default; they stay hidden until `restore`), `close` (the apps close, what burned stays hidden) or `keep` (they show again); `duration_ms` | the `burned` window ids, `after` and `duration_ms`; an error while the effects are off |
| `restore` | none | the `restored` window ids: the windows that a burn hid show again |

`choractl effect burn --all` calls `burn`; `--window ID` names a window,
`--close` is `after: close`, `--dry-run` is `after: keep` and
`--duration MS` the time. `choractl effect restore` calls `restore`.

A burn takes a snapshot of each window with a shader node that has
`snapshot` (see the node properties in the [API](api.md)), asks the owner
of the window to hide it (D58), lets the burn shader play on the snapshot
with an animated `progress`, and at the end removes the snapshot. Then:

- `hide`: the windows stay in the scene with opacity 0. `choractl state
  effects` lists them under `hidden`, and `restore` shows them again. A
  look drops what it draws for a hidden window: tiling its tile and focus
  fill, the construct its pane, mirror image, shadow and label, mc the
  window on its page, xp the frame of the group. `chora-mc` and
  `chora-construct` also close a window that `close` asks for.
- `close`: the windows are asked to close, as by their close button.
- `keep`, the dry run: the windows show again with the opacity they had.

In construct, `all` burns every pane of the space where it stands: the
faces of the cube and the windows on them, the cards of a cylinder, the
notes, and the panes of windows, of window managers and of plugins.
With `close` the apps behind them close: a window on its pane, and the
windows on the output that a face or a manager's pane shows.

A burn closes or deletes no window unless `close` says so. The plugin
keeps the list of hidden windows in
`$XDG_STATE_HOME/chora/effects-hidden.json` (by default under
`~/.local/state`), with the socket of the core, so a restart of
`chora-effects` finds it again and `restore` works; a file of another core
or a window that is gone counts for nothing.
The cost of a burn is one shader pass over each window, which the frame
budget of the core watches like every effect (`effects.dropped`).

## chora-assistant

`chora-assistant` is the host of the HUD folders (`hud.md`). It shows the
state of the voice agent (D65) as a figure, its
sentences in a bubble, the question of the agent as a card and a badge
while the mic is muted. The figure stands in the work area of the first
output, and comes to yours when you open the chat there. It is a block of the XP split (D73) and connects
with the client name `assistant`. It exports the methods of its settings,
`state.get`, `clock.step`, and `chat.show` and `chat.hide`, which are not
privileged (`voice.md`, section 19).

| Option | Default | Meaning |
|--------|---------|---------|
| `--assets DIR` | `CHORA_ASSISTANT_ASSETS` | the asset folder of a flavor, which replaces the HUD folder of the setting `hud` |
| `--config FILE` | `chora/chora-assistant.yaml` in `$XDG_CONFIG_HOME` | the settings file |
| `--check-hud DIR` | | checks a HUD folder, prints each problem with its file and key, exits 1 when there is one |
| `--list-huds` | | lists the HUD folders by name |
| `--use-hud NAME` | | checks the folder and writes `hud: NAME` to the settings file; `default` takes the line out |

`plugins/chora-assistant/assistant.yaml` of the source tree is the default
and lists every option. The file and its changes work as for `chora-notify`.

| Option | Default | Meaning |
|--------|---------|---------|
| `enabled` | `true` | the figure shows while the voice agent is connected |
| `position` | `null` | the corner of the first output where the figure shows; `null`: the place of the voice panel of the folder |
| `hud` | `neutral` | the name of the HUD folder when no rule of `huds` matches: `$XDG_DATA_HOME/chora/huds/NAME`, else `/usr/share/chora/huds/NAME`, else `plugins/chora-assistant/huds/NAME`, `plugins/chora-NAME/hud` or `flavors/NAME/assets/assistant` of the source tree when the binary runs from `target/<profile>/` |
| `huds` | the folder of each look, see [Folders by context](hud.md#folders-by-context) | rules `{when: {...}, folder: NAME}`; the first whose `when` matches the context (`wm`, `space`, `app`, `state`, `agents`, `chat`, `output`) names the folder that draws; the name `@look` stands for the folder of a look that named itself with `look.theme` and ships one; see `hud.md` |

`chora-assistant` subscribes to `voice.*`. The figure shows a state of the
agent with the picture that the folder names for it: `asleep`,
`listening`, `thinking`, `working`, `question`, `speaking` or `idle`. The
figure blinks while the agent is idle, leans in while it listens, looks up
and sways while it thinks, bounces while it speaks and raises its eyebrows
when it asks. While the agent sleeps, the figure shows dimmed: the mic
still listens for the wake words. Only the events of the client `voice`
itself move it. The node `hud-state` carries the state in words in its
`text` meta key. Each sentence of `voice.say` shows in a bubble above the
figure, which fades out three seconds after the sentence ends.

`voice.confirm` shows as [the question card](hud.md#the-question-card) above
the figure until the event with `done` and the same `id`. A press of a person
on Yes or No calls `voice.confirm.answer {id, yes}`.

While the assistant is enabled, `chora-assistant` calls `indicator.claim`
of the agent at its start and after the agent connects. A click on the
figure does the `action` of the folder: it mutes the mic of the agent and turns it on again, or
opens the chat, as in xp and tiling. A click on the badge of a muted mic turns it on ([The mic](hud.md#the-mic)). The figure
goes when the agent disconnects, and `enabled: false` turns it off.

A flavor names its look with `--assets DIR`. A `DIR` with a `hud.yaml`
is a [HUD folder](hud.md), as `flavors/xp/assets/assistant`, whose
voice panel shows `paperclip.svg`, the paperclip of the XP flavor. A `DIR`
without one is an asset folder, which holds:

| File | Content |
|------|---------|
| `values.yaml` | `font`, as for `chora-notify`; `margin`, the distance of the figure from its corner; `speech`, the look of the bubble with the keys of `card` of `chora-notify`; `buttons`, read and ignored, since the card is the host's; a key that the file leaves out takes the neutral value |
| `dot.svg` | the dot, with a group for each state, named as above |
| `fonts/` | font files, optional |

`plugins/chora-assistant/huds/neutral` is the neutral HUD folder, a dot that
changes its color with the state, and the row "Chat ..." with a row for each
helper. `plugins/chora-tiling/hud` is the folder of the tiling
flavor: the same dot, which opens the chat, and no row, since the helper word
of the bar is the door.

## Flavors

A flavor is a directory with systemd user units, the target
`chora-<name>.target` and the files of a look. `chora-flavor <name>` looks for
the directory in `~/.config/chora/flavors/` first and then in
`/usr/share/chora/flavors/`. It imports `WAYLAND_DISPLAY`, `CHORA_SOCKET`,
`CHORA_FLAVOR_DIR` (the directory that it found), `CHORA_SHARED_DIR` (the
scripts that every look shares) and the X11 `DISPLAY` of
`xwayland-satellite` into the systemd user manager. So every unit of the
flavor starts with them. It links the units of the directory, tells
systemd that chora is ready, and starts the target. The target starts the
services and the plugins. systemd handles start, restart and order, so
chora needs no service manager. A unit that dies starts again after
a second, and after some deaths in one session after up to 10 seconds; none stays away. `chora-flavor` is not for nested use:
its variables would reach the units of the host session.

### Sessions

The login screen shows a session per flavor, twice:

| Session | Starts |
|---------|--------|
| chora (uwsm), chora (Windows XP, uwsm), chora (construct, uwsm), chora (mc, uwsm) | `uwsm start -e -D chora -N chora -- chora -- chora-flavor <name>` (D50) |
| chora, chora (Windows XP), chora (construct), chora (mc) | `chora-session <name>`, without uwsm |

The uwsm sessions show only when uwsm is installed. uwsm is not in
Fedora 44, so there the sessions without uwsm are the fallback (D50).
uwsm runs chora as
the user unit `wayland-wm@chora.service` and binds it to
`graphical-session.target`. Under uwsm, `chora-flavor` calls `uwsm
finalize` with its variables: uwsm exports them, marks chora as ready and
removes the variables again when the session ends. Before chora starts,
uwsm sources `/etc/xdg/uwsm/env-chora`. Without `XKB_DEFAULT_LAYOUT`,
this file takes the keyboard layout of the system from `localectl`.
`~/.config/uwsm/env-chora` adds variables of the user.

`chora-session` does the same without uwsm. It sources
`/etc/xdg/uwsm/env-chora`, imports the environment of the login into the
systemd user manager and runs chora as `chora@<name>.service`. The unit
drops a `WAYLAND_DISPLAY` and a `DISPLAY` that another session left in
the user manager, because chora would then run nested. When chora ends,
`chora-session` stops the units of the graphical session. Log out ends
chora in this way, and `chora-session` ends the login. A chora
that a login left behind, as `loginctl terminate-session` does, ends at the
next login of this kind; one whose login is still open makes `chora-session` refuse.

### The lock

The screen of every look locks by itself: after 5 minutes without input,
before the machine sleeps, as after a closed lid or Stand By, and on
`loginctl lock-session`. The unit `chora-<flavor>-swayidle.service` runs
`idle.sh` of the shared folder, which starts swayidle. swayidle holds the sleep
back until `power.sh lock` has locked the screen with swaylock, through the
session lock protocol of the core. When swaylock dies, the session stays
locked and black, and `power.sh` starts it again after a second, unless its
configuration has `daemonize`, which hides its end. When
swayidle or swaylock is not installed, a notice says so at the login.
`systemctl --user edit chora-<flavor>-swayidle.service` with an empty
line `ExecStart=` and then your own changes the times.

### The password of an administrator

A program that mounts an internal disk or installs a package asks polkit, and
polkit asks the person through an agent. chora has no agent of its own: the
unit `chora-<flavor>-polkit.service` starts the one that is installed,
through `polkit.sh` of the shared folder, which knows those of LXQt, Xfce, MATE,
GNOME and KDE. Without one, polkit refuses and no window asks. Install one
([Install](install.md#what-you-install-by-hand)) and log in again.

### Screen sharing

Browsers and video calls share the screen through `xdg-desktop-portal`,
which hands the work to `xdg-desktop-portal-wlr` (D37). Both sessions set
`XDG_CURRENT_DESKTOP=chora`, and `chora-flavor` adds the name of the look to
it, for example `chora:chora-xp`, and gives it and
`WAYLAND_DISPLAY` to systemd and D-Bus, so that the portals start with
them. `chora-flavor` also stops a portal that an earlier session in the
same user manager started. The next call starts it again with the
variables of chora. While another graphical session of the user is
open, the portal stays. The packages install two files:

- `/usr/share/xdg-desktop-portal/chora-portals.conf`: for
  `XDG_CURRENT_DESKTOP=chora`, screen sharing and screenshots go through
  `xdg-desktop-portal-wlr`, the other portals through
  `xdg-desktop-portal-gtk`. Flatpak programs keep their logins in
  `gnome-keyring`, when it is installed (the portal Secret).
- `/etc/xdg/xdg-desktop-portal-wlr/chora`: fuzzel asks which output or
  window to share, in the style of the look (`share.sh` of the shared folder). `~/.config/xdg-desktop-portal-wlr/chora` replaces it,
  for example with `chooser_type=none` and `output_name=eDP-1` to share
  that output without a question.

`xdg-desktop-portal-wlr` captures through `ext-image-copy-capture`, and
through `wlr-screencopy` on older versions. It shares outputs, and
windows of `ext-foreign-toplevel-list`. The core copies through shm, so
each frame takes a copy on the CPU, and the shared picture has no
cursor. The portal runs on the Wayland socket of the session, which has
every capture protocol. A client of a client socket needs the grant
`screen.capture` (see [API](api.md)).

### The buttons of a window

GTK programs, Firefox and LibreOffice that draw their own title bar show only
Close, unless a setting of GNOME, `button-layout`, names more. In the XP
session they show Minimize, Maximize and Close: the packages install
`/usr/share/glib-2.0/schemas/chora-xp.gschema.override`, a default for the
desktop `chora-xp`. chora writes nothing into your settings, and a layout that
you set yourself comes first:

```sh
gsettings set org.gnome.desktop.wm.preferences button-layout 'appmenu:close'
```

Without a package, copy the file from `dist/session` and run
`glib-compile-schemas` on the folder. The faces of XP in the construct have the
buttons of the construct session, only Close.

### X11 programs

`xwayland-satellite` runs X11 programs as Wayland windows. When it is
installed, `chora-flavor` picks a free display, for example `:0`, and
gives `DISPLAY` to systemd and D-Bus. The unit
`chora-<flavor>-xwayland.service` of each flavor then starts
`xwayland-satellite` on this display. The X11 windows are toplevels like
all others, so `chora-tiling` tiles them.

### The tiling flavor

The package installs the tiling flavor (D51):

```text
/usr/share/chora/flavors/tiling/
├── chora-tiling.target               # wants the units below, with the notifications
├── chora-tiling.service              # chora-tiling
├── chora-tiling-assistant.service    # chora-assistant: the voice HUD and the chat
├── chora-tiling-xwayland.service     # xwayland-satellite
├── chora-tiling-notify.service       # chora-notify: the notifications
├── chora-tiling-waybar.service       # the panel
├── chora-tiling-swaybg.service       # the wallpaper
├── wallpaper.png                     # Ink with two glows
├── wallpaper-paper.png               # the same in Paper
├── chora-tiling-swayidle.service     # the lock while nobody is there and before sleep
├── chora-tiling-polkit.service       # the window that asks for the password of an administrator
├── chora-tiling-kanshi.service       # the output profiles of the user
├── foot.ini                          # the terminal: JetBrains Mono, padding, the palette
├── fuzzel.ini                        # the launcher: opaque, the palette
├── swaylock.conf                     # the lock screen in the palette
├── give.sh                           # Move window to the xp desktop (and mc, construct): choractl give
├── settings.sh                       # the card of the settings, or chora-tiling.yaml in $EDITOR (else nano or vi) in foot
├── wallpaper.sh                      # swaybg again after a new theme, where no unit runs it
├── applications/                     # the entries of the three looks
└── waybar/
    ├── config.jsonc                  # the modules of the panel
    ├── style.css                     # the look of the panel, three islands
    ├── colors.css                    # the palette, Ink; style.css reads it
    ├── icons/                        # apps, keys, settings and power, in the colours of the theme
    ├── tags.sh                       # the lines of the tag modules, from the answer of tiling
    ├── layout.sh                     # the layout word
    └── tags.jq                       # the number and the class of each tag
```

The units of waybar, swaybg, kanshi and `xwayland-satellite` start only when the
program is installed. The packages require fuzzel (1.11 or later, for the
mouse) and recommend uwsm, foot, waybar
(0.10.0 or later, built with the time zones of C++20 as in Fedora; else the
clock shows the letter `L` before the day), jq, swaybg, swayidle, swaylock,
kanshi, `xwayland-satellite`, `xdg-desktop-portal-wlr` and
`xdg-desktop-portal-gtk`. `chora-tiling-notify.service` starts
`chora-notify`, the only notification server of the flavor: it shows the
notices of the plugins and serves `notify-send` for other programs, in the
neutral asset folder (`chora-notify.yaml` changes its times and corner).
While the chat panel is open at the right, a card stands to its left.
The helpers of the scripts
are recommended too: grim and slurp (screenshots), wl-clipboard
(`wl-copy`) and libnotify (`notify-send`). The fonts are Inter (Arch
`inter-font`, Fedora `rsms-inter-fonts`), JetBrains Mono (`ttf-jetbrains-mono`,
`jetbrains-mono-fonts`) and TeX Gyre Pagella for chora-mc, in the packages.

- **The panel**: waybar with the configuration of the flavor. It shows only
  modules that need no IPC of sway, in the words of a person: the tags of
  the output, the clock, the volume, the network (`Connected`, the name of
  a wireless network or `Offline`, with the address in its tooltip), the
  battery and the tray. In a large text size that has no room for all of
  them it leaves out the month, which the tooltip of the clock has, the
  network and the layout; how many windows are hidden it still says. In a session with a German locale
  `waybar/words-de.json` gives its fixed words. Without the locale of the session on the
  machine the clock has English words. The hidden module `custom/tags` runs `waybar/tags.sh`,
  which asks `choractl call tiling get_tags` once and lets `jq` with
  `waybar/tags.jq` write a line for each of the nine tag modules, with the number and a class: `current` for a shown tag, also when empty,
  `occupied`, `empty`, and `urgent` besides; a `current` tag on a screen that is not the one in use is `away`. The classes carry no markup;
  `style.css` draws them.
  The look is `waybar/style.css` with the palette `waybar/colors.css`
  (`@define-color` tokens: `base`, `surface`, `surface-2`, `line`, `text`,
  `muted`, `accent`, `on-accent`, `accent-2`, `urgent`). The panel is
  three floating islands, left, centre and right, each 32 px high and
  radius 10, 8 px from the top and 12 px from the sides, in Inter. One
  spacing of 6 px on each side of an item makes every gap between items,
  separators and island edges 12 px. The islands are `surface` with a 1 px
  edge in `line`. The current tag is an `accent` pill with a line of `accent-2` on its
  top edge, on a screen that is not in use only a 1 px ring of `accent`; an occupied tag has a line of `accent` under it, and a hovered
  door gets a 1 px ring of `accent`. The tooltips that remain, of the layout, the
  clock, the network and `No sound`, have the same edge.
  Separators are 1 x 16 px bars of `line` that leave the edge clear. The
  layout word is centred in its chip, which starts 6 px after the separator and
  keeps a least width of 100 px, so the left island keeps its width through the
  layouts.
  The icons of **Apps**, **Keys**, the gear and the power sign are pictures in `waybar/icons/`, drawn as backgrounds, in the
  colours of the theme; **Apps** and **Keys** are drawn alike, in the colour
  of the text. The doors (**Apps**, **Looks**, the helper word, **Keys**, the gear and the power
  icon) have no tooltip: a click shows what they open (a right click on the helper
  word switches the microphone, as its key does), and a tooltip under a
  pointer at rest would stand over a tile when the launcher or a new window
  takes the focus; the key list names their keys. The month of the clock
  marks today in bold and underlined.
  **Looks**, after **Apps**, names where it leads: the word is `Looks` while no
  other look runs, `Looks: xp` while xp runs and `Looks: xp, mc` for several
  (`waybar/looks.sh`, read again when a look joins or leaves). It opens a menu with the prompt `Move this window to `
  and one row for each other look that runs (a client of the core: xp, mc or
  construct), in the words of the key list: `Move window to the xp desktop`.
  A row hands the focused window over with `give.sh`, as `Super+Alt+2` to `4`
  do. While no other look runs no menu opens, and a notice says `No other look
  is running`. Escape closes the menu, and so does a click outside it and
  a switch to another workspace (`chora-tiling --launch looks`).
  Digits are tabular, so a number sits in the middle of its pill.
  `waybar.sh` copies the style, the colours and the icons into the runtime
  directory, from `chora-tiling/theme/` when `chora-tiling` wrote it; a
  `colors.css` in `chora/tiling/` of the config directory wins only when it
  is newer than the one that `chora-tiling` wrote.
  Change a colour in `colors.css` and the whole panel follows. Every
  label keeps 4.5:1 on `surface`, an empty tag too: it is `muted`, not
  dimmed, because it is a door that a person clicks.
  Every part of the panel is a door for the mouse. Left island: **Apps**
  runs the launcher (`chora-tiling --launch fuzzel`), the numbers 1 to 9 view that
  tag (`view_tag`), and the layout word, such as "Tile" or "Fair", goes to
  the next layout (`next_layout`), or, while it says "1 hidden", shows that
  window again (`restore_minimized`); `waybar/layout.sh` turns the layout into
  the word, in German with a German locale. Right island: **Keys**, which
  shows the key list (the method `show_keys`), the gear, which opens the settings (the method `show_settings`), and the power icon, which opens the power
  menu. Change the commands in `on-click` of `config.jsonc`.
  The bar follows the tags and the layout at once: after each event
  `chora-tiling` compares the tags and the layout with what it last
  showed and, when they differ, sends `SIGRTMIN+1` to the waybar that
  `waybar.sh` recorded in `waybar.pid` in `chora-tiling/` of the runtime
  directory. The helper word gets `SIGRTMIN+2` and the word of Looks
  `SIGRTMIN+4` in the same way. These modules also ask
  every 30 seconds, in case a signal is lost.
  The volume module runs `waybar/volume.sh`, which waits for a change that
  PipeWire tells (`pw-dump --monitor`), asks
  `wpctl` of WirePlumber for at most 2 seconds and prints `Volume 40%`,
  `Muted` or `No sound`; the tooltip of `No sound` says
  why: `wpctl not found`, `No output device` or `No answer`, in German
  with a German locale. Without `pw-dump` it asks every 5 seconds, and at once after the wheel, a volume key or the slider. Its width stays the same at each level, so no
  other word moves. A click opens the settings at the row of the sound,
  with its slider and the button Mute, and the wheel changes the volume.
  The helper module runs `waybar/helper.sh`, which prints
  the word of `chora-chat --door`: `No helper`, or the name and the state
  of a helper, such as `coder · idle`. A click opens the chat.
  The unit starts waybar through `waybar/waybar.sh`, which leaves out
  the outputs that are not tiling's, such as the output of `chora-xp`
  beside tiling. It reads the outputs again when `chora-tiling` tells with
  `SIGUSR1` that one came or went, and every 30 seconds, and starts
  waybar again when the left-out ones changed. Without jq it ends with
  an error. `chora-tiling` looks 4 seconds after a screen came whether waybar
  has a panel there, or once waybar ran for 10 seconds; without one it sends
  `SIGRTMIN+6` to `waybar.sh`, which ends that waybar and starts the next,
  once for each screen that comes. It does so as well when a screen goes, since
  waybar can hang then. A panel that does not run stays away.
- **The theme**: `appearance.dark` of the [System settings](#system-settings)
  picks the palette: `true` Ink, `false` Paper. Unset, the default, the look
  asks the desktop for its colour scheme (`org.freedesktop.appearance`
  `color-scheme` through the settings portal, else `gsettings`
  `org.gnome.desktop.interface color-scheme`) at the start, on reload and
  within 5 seconds after the portal tells of a change (`gdbus monitor`), else
  every 30 seconds, each time in a thread of its own that gives the portal
  and `gsettings` 2 seconds, so the window manager never waits for the
  answer, and takes Paper, the light palette, when it asks for
  light and Ink, the dark one, when it asks for dark or says nothing. A
  change recolours the focus border, the key
  list and the chip at once, and `chora-tiling` writes `colors.css`,
  `fuzzel.ini`, `foot.ini`, `swaylock.conf` and the icons into
  `chora-tiling/theme/` of the runtime directory and reloads the panel and
  restarts the wallpaper when the scheme changed: with `SIGUSR2` to
  `waybar.sh` and `wallpaper.sh` when they run (their pids are in
  `panel.pid` and `wallpaper.pid` beside the theme), else through the
  units. The colours in
  `look.palette` replace single tokens of either palette. A file is
  written only when its text changed, through a temporary file that
  replaces it, so a reader never sees half a file.
  `chora-tiling --apply-theme [--theme-dir DIR]` writes the same files by
  hand. Paper is `base` `#e9ebf1`, `surface` `#ffffff`, `text` `#1b1e27`,
  `accent` `#6d4aff`. `foot.ini` has both palettes and names the
  one of now, and a change of the scheme sends the open terminals of the flavor
  `SIGUSR1` (dark) or `SIGUSR2` (light), when they handle it. Other running
  programs keep the palette that they started with. `chora-assistant` draws the chat panel in the theme that tiling
  names with `look.theme`.
- **The launcher**: `MOD+space` starts fuzzel in every look (fuzzel 1.11 or later: from 1.11 a left click selects and starts an entry and the wheel scrolls; 1.9.2 and older ignore the pointer, so the Apps button opens a list that answers keys only; before 1.15.1 a click after the wheel can start the wrong entry), and `MOD+r`
  does too, as the default bindings of `chora-tiling` say. The bindings
  start the programs of the flavor with `chora-tiling --launch PROGRAM`, which
  adds the config file of the palette: `foot.ini` for foot, `fuzzel.ini` for
  fuzzel (opaque, Inter 14 px, radius 12, prompt "Start a program" as in every look, the selected row
  in the accent) and `swaylock.conf` for swaylock.
  It looks in `chora/tiling/` of the config directory first (a file of
  yours wins), then in `chora-tiling/theme/` of the runtime directory,
  which `chora-tiling` writes from `appearance.dark` and `look.palette` at each
  start and on reload (`chora-tiling --apply-theme` writes it too), then in
  the flavor: `CHORA_FLAVOR_DIR`, `/usr/share/chora/flavors/tiling`, and the
  `flavors/tiling` of the checkout that the running binary comes from, so a
  session without the variable finds it. The launcher lists the entries of
  `applications/` of the flavor and of the shared folder too: **Chat with a
  helper**, **Screenshot**, **Screenshot of an
  area**, **Light theme**, **Dark theme**, **System theme** and **Move window to the xp desktop** (also the media center and the construct desktop; `give.sh` hands the focused window over like `Super+Alt+2` to `4`, with a notice when it cannot) are the way for the mouse. `chora-tiling --launch fuzzel` without arguments gives fuzzel the list itself, as rows of `fuzzel --dmenu`: the row **Chat with a helper** first (Enter on the preselected row opens the chat, and Escape closes it), then the installed programs, sorted by name, then the rows of the flavor (the theme rows, **Settings**, which shows the settings as `MOD+s` does, and the rows that move a window), so that the nine rows that fuzzel shows always hold the helper (the number at the right of its prompt, `--counter` of fuzzel, counts what matches and all rows, `19/19`; the wheel and Page Down show the next nine), and no Enter takes a screenshot or changes the theme. An entry whose program is not installed is no row. Text that matches no row finds programs by their keywords, their generic name or their command. Text whose first word is an installed program runs as a command. After any other text the list shows again under the row `Nothing found for "TEXT"`. The theme rows are launcher rows of every look (the shared folder, so the launchers of construct and mc list them too): they set `appearance.dark` to `false`, `true` or `null` with `choractl set` and apply it at once; `null`, the default, lets each look keep its own theme (tiling follows the colour scheme of the system). The terminal is JetBrains Mono at 10.5 pt with 16 px of
  padding, so no text touches the rounded corner. `MOD+a` starts `chora-chat`, which opens the chat
  with a helper.
- **The power menu and screenshots**: `MOD+Shift+e` and the power icon of
  the panel open the menu of `power.sh`, the launcher in menu mode with the
  prompt "Power" and four words: Lock, Log out, Restart and Shut down. The last three
  say that unsaved work will be lost and ask once, with Cancel first. A second click on the icon closes the menu (swaylock in the palette, with a notice when it does not start,
  the end of chora, or under uwsm `loginctl terminate-session "$XDG_SESSION_ID"`, or `loginctl terminate-user "$USER"` when
  that is not set, `systemctl reboot`, `systemctl poweroff`, with a notice when the system refuses).
  A session with no session bus shows no notice: the line goes to stderr.
  `Print` or `MOD+Print` takes a screenshot of all screens and `MOD+Shift+s` of an
  area that slurp lets you select: `screenshot.sh` writes it to
  `Screenshots` in the folder that `xdg-user-dir PICTURES` names (without that
  program `$XDG_PICTURES_DIR`, else the one of `user-dirs.dirs`, else `~/Pictures`), names
  the file in a notice of `chora-notify` (`notify.show`, else `notify-send`) and copies
  it with `wl-copy` when that is there. A click on
  the notice opens the picture with `xdg-open`, in every look, and a notice says so when no
  program opens it (`open.sh`). grim is needed, and slurp for an area. Both scripts are found like the config
  files, `chora/tiling/` of the config directory first, then the flavor, and
  last the folder `shared` beside the flavors
  (`/usr/share/chora/flavors/shared`, or `$CHORA_SHARED_DIR`), which every
  look uses: it holds `power.sh`, `screenshot.sh`, `screencast.sh`, `mic.sh`,
  `brightness.sh`, `open.sh`, `idle.sh`, `polkit.sh` and `applications/` with
  the entries for the chat, the screenshots and the theme.
  A script that is in none of them is an error on stderr and a notice of
  `chora-notify` ("Power menu not installed", "Screenshot not installed";
  the stderr line alone when `chora-notify` is not running), never a key
  that does nothing.
- **The lock**: [the lock of every look](#the-lock), with swaylock in the palette.
  `MOD+Shift+Escape` locks at once.
  The core has no protocol to turn outputs off yet, so the screens stay on.
- **The wallpaper**: `chora-tiling --launch swaybg` shows `wallpaper.png`,
  Ink with a violet glow at the top left and a teal one at the bottom
  right, or `wallpaper-paper.png` when the theme is Paper. A
  `wallpaper.png` in the `chora/tiling/` folder of the config directory
  wins in both. To change the command:

  ```bash
  systemctl --user edit chora-tiling-swaybg.service
  # [Service]
  # ExecStart=
  # ExecStart=/usr/bin/swaybg --image %h/Pictures/wall.png --mode fill
  ```

- **The outputs**: kanshi starts only when `~/.config/kanshi/config`
  exists, because it fails without profiles. The core takes the
  configuration through `wlr-output-management`. An example with the
  names that `wlr-randr` prints:

  ```text
  profile docked {
    output eDP-1 disable
    output "Dell Inc. DELL U2720Q *" mode 3840x2160 scale 1.5
  }
  profile mobile {
    output eDP-1 enable scale 1.25
  }
  ```

A copy of the directory in `~/.config/chora/flavors/tiling/` replaces it,
also the configuration of waybar. The scripts of the folder `shared` still
come from the package. A copy does not follow an update: one of 0.9.0-rc.3
starts its old bar and no `chora-notify` and no `chora-assistant`. Compare
it with the package after an update, or move it away. `systemctl --user edit
UNIT` changes a single unit. A user who enabled `waybar.service` of the
waybar package gets a second panel; `systemctl --user disable
waybar.service` ends it.

### The XP flavor

The XP flavor is the showroom (D39): a stacking desktop in
the style of Windows XP and one of the four looks of the daily driver
(D51). `chora-xp` connects with the client name `xp`.

```text
/usr/share/chora/flavors/xp/
├── chora-xp.target              # wants the units below
├── chora-xp.service             # chora-xp
├── chora-xp-notify.service      # chora-notify --assets .../assets/notify
├── chora-xp-swayidle.service    # the lock while nobody is there and before sleep
├── chora-xp-polkit.service      # the window that asks for the password of an administrator
├── chora-xp-assistant.service   # chora-assistant, the xp folder by the rules of huds
├── chora-xp-xwayland.service    # xwayland-satellite, if installed
├── assets/notify/               # the XP folder of chora-notify, with a link to the fonts
└── theme/                       # SVG files, fonts, wallpaper and cursors
```

When `launcher` is `fuzzel`, `chora-xp` starts it with `theme/fuzzel.ini` of the
flavor: Tahoma, the colors of XP, opaque, the prompt "Open:". A launcher with its
own `--config` keeps it.

The session "chora (Windows XP)" on the login screen starts it with the XP
cursors, which the package installs to `/usr/share/icons/ModernXP`.
`theme/README.md` lists the source and the license of every file of the
theme. Without `--theme` or `CHORA_XP_THEME`, `chora-xp` uses this installed
theme, else the `flavors/xp/theme` of the source tree when the binary runs
from `target/<profile>/`.

When the files of Windows XP are installed in the XDG data directory, as
`get-microsoft-files.sh` of `kde-plasma-winxp-launcher` does, `chora-xp`
uses them instead of the free files of the theme:

- `fonts/WindowsXP/`: XP's Tahoma for the text, Trebuchet MS Bold for the
  titles and Franklin Gothic Medium Italic for the start button. These
  fonts go before the system fonts, so XP's Tahoma wins over the Tahoma
  of newer Windows.
- `wallpapers/WindowsXP/*.jpg`: Bliss (`bliss.jpg`) is the wallpaper
  instead of Bløff, and Display Properties > Desktop lists all of them.
- `sounds/WindowsXP/stereo/`: XP's sounds. `login.wav` plays when
  `chora-xp` starts, `logout.wav` on Log Off, `shutdown.wav` on Turn Off
  and nothing for a notification. The first of `pw-play`, `paplay`
  and `canberra-gtk-play` on the `PATH` plays them in the background.

The Luna GTK theme and the icons of `xfce-winxp-tc` give GTK
applications, such as the file manager, an XP look. They hold
non-free files of Windows XP: the user installs them, and chora does
not ship them.

`chora-xp` draws everything as image nodes. It rasterizes the SVG files of
the theme with resvg into PNG files in `$XDG_RUNTIME_DIR/chora-xp/`. It
renders each picture once, at the largest scale of the outputs, but at
most 4. Thus text and icons stay sharp on a scaled output. After a change
of the scale, it renders the pictures again. The borders of windows and
dialogs and the background of the taskbar stay at scale 1. The core
reads the insets of a slice in pixels of the file. The pictures:

- a frame around each window, with its title and the minimize, maximize
  and close buttons; a window that draws its own frame, as GTK programs
  do, gets none;
- a taskbar at the bottom of the work area of each output, with the start
  button, one button per window of the current desktop, four desktop
  buttons and a clock; the button of a window that asks for you on its own
  is orange until you go there, also when its window is on another desktop,
  and your keys stay where you type;
- the start menu with the full name of the account (the login name when
  the comment of the account is empty), two pinned rows, Terminal with
  "Type commands" and Chat with a helper with "Ask in your
  words", then the `programs` without subtitles, places, the Control Panel,
  Help and Support, Search, Run, Log Off and Turn Off Computer, and All Programs
  with the applications of
  the desktop files in `$XDG_DATA_HOME/applications` and `$XDG_DATA_DIRS`,
  in program groups by their main category;
- the windows of a screen that goes, on another screen: they go back to
  their place and size when it returns, except those that you moved or
  resized meanwhile; the monitor is known as in [tiling](#chora-tiling);
- the icons of the desktop, between the wallpaper and the windows;
- the wallpaper below everything: Bliss when it is installed, else Bløff.

The wallpaper and the icons are the program `chora-desk`; the taskbar,
the start menu and their tooltips are the program `chora-panel`.
`chora-xp` starts and ends both; when one ends by itself, it starts
again. They have no settings of their own.

The start menu, the Run list, the desktop icons and `Super+e` start a
program with `choractl run` (D42) and follow it until its first window
shows, which the activation token of the start tells. `chora-xp` shows
what happens as a balloon of `chora-notify` on the session bus; without
a notification server it writes the same words to its log:

- A command that is a plain program name, such as `thunar '/'`, and whose
  program is not on `PATH` never starts. The balloon "Cannot open
  NAME" says that it is not installed. NAME is the program of the command,
  without directory and arguments, for example `thunar` or `libreoffice`.
  Other commands, such as `./app`, `VAR=1 app`, `env VAR=1 app`,
  `cd dir && app`, a quoted program or a shell builtin, run as they are:
  the shell finds the program, or does not.
- A program that is still starting after 2 seconds shows "Starting NAME".
  The balloon stays until the window shows or the program ends; a
  program that runs without a window is neither served nor failed, and no
  timer ends the wait for it. A program that opens in less than 2 seconds
  shows no balloon. A program that ends with an error before its window
  shows gets "Cannot open NAME" at once, unless a window of another start
  opened or an open window came to the front meanwhile: a launcher such as `xdg-open` or a browser may hand
  its work to a program that runs already, and exit. A program that ends
  without an error may have done that too, so it has 30 seconds after its
  end to show a window, or the same balloon says that it ended without
  one. The end is checked once a second, so a message can come up to a
  second late.
- For a file of the desktop, NAME is the name of the file, not `xdg-open`.
- The program list of every look says the same of a program that a person
  picks from it. One that has a window already says nothing: it handed its
  work to that. A command typed into the list may end without a window.

The balloon of the start needs `chora-notify`, which the unit
`chora-xp-notify.service` starts. A program that needs X11, as the
LibreOffice of a build without the Wayland plugin does, needs
`xwayland-satellite` (`chora-xp-xwayland.service`); without it, it ends at
once and gets the messages of a program that opens no window.

A click on a window raises and focuses it. The dialogs that it opened stay above
it. A drag of a title bar moves the
window, and a double click maximizes it. A program that draws its own title
bar, as Firefox does, moves the same way, and a drag of that bar pulls a
maximized window off in its size of before. `chora-xp` claims the box around the work areas
of its outputs (D55). `--output NAME` limits it to some outputs. A window
dragged out of these work areas goes to the window manager whose claim
holds the drop point, with `remove` and `to`. Without one there, or when
the core refuses, the window stays. A new window opens on the output
that the pointer entered last, at the start on the first one. When the active
window goes, the one that lies on top of the rest is next, also a dialog of
xp. When `chora-xp` starts on virtual outputs only and has no
window yet, it leaves the keyboard where it is, with the client that
shows the outputs. A title bar
dropped on an output of `chora-xp` that shows no part of the window, as
on another virtual output, puts the window there, under the pointer. When
all outputs of `chora-xp` are virtual ones, it has no desktops of its
own: the taskbars show no desktop buttons, the keys and Super with the
left button turn nothing, and `turn_to` does nothing. A construct shows
such outputs on its cube, the one cube of chora (DB12): each face is one
desktop, the desktop buttons turn that cube, and the construct holds the
turn keys and the Super drag. On a screen `chora-xp` has four
desktops and draws no cube: a desktop button, `turn_to`, `Ctrl+Alt+Left`
and `Ctrl+Alt+Right` show a desktop at once, and a Super drag over a
quarter of the screen shows the next desktop (to the left) or the one
before (to the right). `chora-xp` grabs these bindings
again when a screen joins its outputs, and lets them go when the last
screen leaves. A drag of the border of the frame
resizes the window: the 4 pixel border and 6 pixels of the shadow outside
it take the press, and the corners reach 16 pixels along both edges. The
client gets the new size once per frame while the button is down, and the
edges that the drag does not move stay in place. A window is at least 112
by 35 pixels with its frame, so that the buttons of the title bar fit. A
window that draws its own frame resizes from a strip of 6 pixels around
it. A maximized window does not resize, and a window does not wobble while
it resizes. The pointer keeps its arrow over the border: plugins cannot
set the cursor. The core reports no size limits of a client yet, so a
client that wants another size than it gets simply takes its own, and the
frame follows it.

A right click on a title bar, a click on the icon of a title bar and a
right click on a task button open XP's system menu, in the look of the
context menus below: Restore, Move, Size, Minimize, Maximize and Close in
bold with `Alt+F4`, with XP's glyphs. Restore is gray unless the window is
maximized, on the full screen or minimized, Minimize is gray for a minimized
window and Maximize for one that is maximized or on the full screen. Move and
Size are always gray: `chora-xp`
moves and sizes windows with the mouse, and does not have XP's keyboard
commands for them. Send To, under Maximize, hands the window to another
look with a click, as `Super+Alt+1-4` does: one row each for Tiling desktop,
Media center and 3D space, gray while that look is not running. The click on the icon opens the menu below the icon, the others at
the pointer. A double click on the icon closes the window, as on XP. A maximized window fills the work
area above the taskbar. A program that asks for the full screen, as a video
or a presentation does, gets its whole output without a frame, or the output
that the program names, and the
taskbar of that output is away while nothing lies over the window. The start
menu, another window or a dialog brings the taskbar back. The program ends the
full screen, or Restore of the system menu does, and the window returns to its
place. When an output changes, for example its mode or
its scale, its shown windows and dialogs move back into its work area. A window that
does not fit shrinks to it. A window that comes 1 s or more after its start,
while the person went on in another window, opens behind that window, and its
task button lights up. So does each further window of that program, until
the person goes to one of them. A window that comes while a menu is open that
the person opened after its start leaves the menu open, and has the keyboard
when the menu shuts. A click on a task button shows or minimizes its
window. Buttons light up under the pointer, and so do the entries of the
start menu. All Programs and its groups open their cascading menus when
the pointer rests on them for 400 ms, on the label of a row as well as
on its arrow, or on a click. A click on a program
starts it and closes the menu; a click outside closes the menu. The open
menu takes the keyboard. Up and Down move in a column or a cascade. Left
and Right go between the columns and into and out of the cascades.
A letter goes to the next entry that begins with it; `L` and `U` open
Log Off and Turn Off Computer where no entry begins with them.
Return starts the entry. Escape closes the innermost cascade, then the
menu.

`chora-xp` draws no programs into the scene except the dialogs of the XP
shell (D63): Log Off, Turn Off, Display Properties, Taskbar and Start
Menu Properties, Date and Time Properties, Sounds and Audio Devices and the
Control Panel.
Folders open in the file manager of the setting `file_manager`, `thunar`
by default: My Documents, My Pictures and My Music of the start menu
(`XDG_DOCUMENTS_DIR`, `XDG_PICTURES_DIR` and `XDG_MUSIC_DIR`, else the
home directory and its folders `Pictures` and `Music`), and My Computer
as `/`. `chora-xp` adds the folder to the command, for example
`thunar '/home/user/Music'`.

The desktop of the first output shows XP's icons in a grid of 80 by 88
pixels: My Documents (`XDG_DOCUMENTS_DIR`, else the home directory) and My
Computer at the top left, then the folders and files of the Desktop folder
(`XDG_DESKTOP_DIR`, else `~/Desktop`) by name, folders first, in columns
from the top. The Recycle Bin sits at the bottom right, 16 px above the
paperclip of the helper, and shows whether
`$XDG_DATA_HOME/Trash/files` has files. A desktop file shows its name and
icon. A program, a desktop file or a window without an icon gets XP's
icon of a program, `application-x-executable` of the icon theme. Each
label is Tahoma in white with a black shadow, in at most two
lines. `chora-xp` looks at the Desktop folder and the trash once a second.
The icons that stay keep their cells. A new icon takes the first free
cell of the columns.
My Network Places is left out, because without a network browser it opens
nothing.

A click selects an icon: its label turns white on dark blue, with a dotted
focus rectangle while no window has the focus. A click on the empty
desktop takes the selection away. A double click opens the icon. A
folder and My Documents open in the file manager, My Computer opens `/`
and the Recycle Bin opens `$XDG_DATA_HOME/Trash/files` in it. A desktop
file runs its program, and any other file opens with `xdg-open`. A drag
moves an icon to the nearest free cell of the grid, until `chora-xp` ends.
A drag on the empty desktop draws XP's selection rectangle, in XP's
selection blue with a translucent fill and a line of 1 pixel, and selects
every icon whose picture or first line of its label it touches, while it
grows and shrinks. A drag of one of the selected icons moves all of them,
each to the cell at the same offset; if one of them would land on an icon
that stays, or two in one cell, they all go back. A click on one of the
selected icons selects it alone, and a click on the empty desktop selects
nothing. Icons dropped on a window or on the Recycle Bin go back to
their places: `chora-xp` changes no file.
XP has one desktop, so the icons stay in place when another of the four
desktops shows.

The right button opens XP's context menus: white, with a gray border, a
soft shadow and the selection in XP's blue. A click on a row does what it
says and closes the menu; a click outside closes it. An open menu takes
the keyboard. Up and Down move the highlight over the enabled rows.
Right opens a submenu, Left closes it. Return does what the row says.
Escape closes the submenu, then the menu. Home and End go to the first and
the last row. Once a key works the menu, it underlines XP's access keys.
A letter acts on the row of its access key, or goes to the next one of
several. A drop-down list opens on its current value.
While no window has the focus, the desktop takes the keyboard: Shift+F10
and the Menu key open the menu of the selected icon, or of the desktop.

- **The taskbar**: Cascade Windows and Tile Windows Horizontally (one
  above the other) or Vertically (side by side) arrange the windows of
  the current desktop on the output of the menu; Show the Desktop
  minimizes them. Lock the Taskbar, Toolbars and Task Manager are gray:
  `chora-xp` neither moves nor sizes the taskbar, and has neither of the
  others.
- **The start button**: Properties opens the tab Start Menu of Taskbar
  and Start Menu Properties. The other rows are gray, since the start
  menu is no folder here.
- **The clock**: Adjust Date/Time, then the rows of the taskbar.
  Customize Notifications is gray.
- **The desktop**: Arrange Icons By Name or Type puts the icons back
  into their columns, in that order; Refresh shows them again; Properties
  opens Display Properties (see below). Paste and Paste Shortcut are
  gray.
- **An icon of the desktop**: the right button selects the icon and
  opens XP's menu of its kind. When the icon is part of the selection,
  the selection stays. The rows act on the icon under the pointer. Open,
  in bold, does what a double click does. The other rows are gray,
  among them Delete and Empty Recycle Bin: the file manager does that.
- **A program or a place of the start menu, or a program of All
  Programs**: Open in bold, and Remove from This List for the programs
  of the left column except Terminal, which removes the program from the setting
  `programs`. Run as, Pin to Start menu, Send To and Rename are gray.

The Control Panel is a window of the size and the layout of XP's, with a
button on the taskbar:

- **Category View** has the categories of XP that `chora-xp` has a dialog
  for. Appearance and Themes, Date, Time, Language, and Regional Options and
  Sounds, Speech, and Audio Devices show their tasks and the icons of their
  dialogs; a task opens its dialog on the right tab. Add or Remove Programs
  opens Set Program Access and Defaults at once. Back and Forward go between
  the categories and the last one.
- **Classic View** has an icon for each dialog. A click chooses one, a
  double click or `Return` opens it.

The pane on the left switches between the two views and opens Help and
Support, and the round button of a box folds it. The menus File, View and Help
close the window, switch the view and open the help. Up opens My Computer and
Search the home folder in the file manager. What the window cannot do is
gray: Edit, Favorites, Tools, Folders, Views and Go. It opens with the view
that it had when it last closed. `start_menu.control_panel: menu` shows the
dialogs as a menu of the Start menu in its place, as with XP's "Display as a
menu".

Its dialogs, described below, are **Date and Time**, **Display**, with the
wallpapers, the effects and the scale, **Set Program Access and Defaults**,
**Sounds and Audio Devices** and **Taskbar and Start Menu**.

**Keyboard Shortcuts** opens Help and Support on the table of the keys, as
`Super+?` does. A key that another client holds is not in it.

Properties of the taskbar menu, and Control Panel > Taskbar and Start
Menu, open XP's Taskbar and Start Menu Properties. `chora-xp` draws this
dialog itself, in XP's Luna style: the frame of the theme with the
title and the close button, tabs, group boxes, check boxes, radio
buttons and push buttons that light up under the pointer. A drag of the title bar moves it,
and it wobbles as a window does, as do Date and Time, Display
Properties and the other dialogs that XP lets move; the Log Off and
Turn Off dialogs stay fixed in the middle. The close button and Cancel close it without a
change, OK takes the changes and closes it, and Apply takes them and
keeps it open. OK and Apply change the setting `taskbar`, as
`settings.set` does. The dialog stays on its desktop and goes behind a
window that comes to the front, as a window does; opened again, it comes
to the front of the desktop that shows.

This dialog and the others take the keyboard when they open and on a
click, so that no window behind them hears what a person types. Tab and
Shift+Tab go from control to control, and a dotted frame shows where the
keyboard is. The space bar presses the control with the frame, Enter
presses OK or the framed button, the arrows choose a tab, a radio button,
a day, a background or a step of the slider, and Escape closes the dialog
without a change. A click on a window gives the keyboard back to it.

Taskbar and Start Menu Properties has two tabs:

- **Taskbar** shows a preview of the taskbar above its check boxes. Lock
  the taskbar is gray, as in the context menu: the taskbar neither moves
  nor changes its size.
  Auto-hide the taskbar lets the taskbars slide away half a second after
  the pointer left them, down to a strip of 2 pixels at the bottom
  edge; the pointer on the strip brings a taskbar back. The work area
  then reaches down to the strip, and maximized windows grow into it.
  Each taskbar of a screen reserves its height, or its strip, at the
  bottom of the work area of the core with `output.reserve`, so that the
  chat, the notifications and other clients keep clear of it.
  Keep the taskbar on top of other windows puts the taskbars above the
  windows, or below them when it is off. Show the clock shows the clock
  in the notification area, or shrinks the area without it. Left of the
  clock, the speaker is an icon of 16 pixels with a bar right of the
  cone that rises with the level, and a red no-sign when the
  sound is muted or unavailable. Its width never changes; the tooltip
  that shows after half a second says `Volume 40%`, `Muted`, `Sound
  unavailable` or `Change failed`, in the language of the session. The
  desktop buttons 1 to 4 are 22 by 22 pixels with the tooltip `Desktop 2
  of 4`, and the clock has the date. `wpctl` runs on a thread of its own,
  at most 2 seconds a call, after each change and every 5 seconds. A click
  on the speaker opens XP's volume control, 81 by 136 pixels on the
  taskbar: a slider that the sound follows while the button holds it, and
  the check box Mute. The arrows move the thumb by 5 %, Page Up and Page
  Down by 20 %, Home and End to the ends; Tab goes to the check box and
  the space bar checks it. Escape and a click outside close it. The
  right button on the speaker opens a menu: Adjust Audio Properties opens
  Sounds and Audio Devices Properties. The
  tooltip of the paperclip names the first helper and its state, as in
  `coder · idle`, says `Voice off` while the microphone is off, and says
  `No helper` while no helper runs. The nodes of the clock and of the
  tooltips carry their text in `meta.text`. Group similar taskbar buttons,
  Show Quick Launch, Hide inactive icons and Customize are gray:
  `chora-xp` has neither grouping, Quick Launch nor hidden icons.
- **Start Menu** shows a preview of the start menu. The Classic Start
  menu is gray: `chora-xp` has only XP's start menu. Customize opens
  Customize Start Menu, whose OK changes the setting `start_menu` at
  once: large or small icons for the programs, how many of them the left
  column lists, 0 to 30 and no more than fit above the taskbar, whether
  All Programs and the Control Panel open when the pointer rests on them,
  whether the Control Panel is a link to its window or a menu, and which
  places the right column shows. A browser and a mail program
  at the top, marks of new programs and recent documents are gray.

A click on the clock, Adjust Date/Time of the clock menu and
Control Panel > Date and Time open XP's Date and Time Properties, drawn
in the same way:

- **Date & Time** shows the month in a drop-down list and the year with
  arrow buttons, the month calendar with weeks from Sunday and the chosen
  day in blue, the analog clock with its moving hands and the digital
  time. A click on the list opens the twelve months, the arrows change
  the year and a click on a day chooses it. Below, it names the time
  zone of the system: `TZ`, else the link `/etc/localtime`.
- **Time Zone** shows the zone with its offset from GMT. XP's world map
  is left out.

chora cannot set the clock of the system without privileges, so the
dialog changes nothing: OK, Cancel and the close button close it, and
Apply stays gray. Internet Time is left out.

Adjust Audio Properties of the speaker's menu and Control Panel > Sounds
and Audio Devices open XP's Sounds and Audio Devices Properties, 404 by
455 pixels, with a button on the taskbar and three tabs:

- **Volume** has a slider and Mute for the default sound output. The sound
  follows the slider at once; the arrow keys move it by 5 %. Without a
  sound output both are gray and a line says why. Place volume icon in the
  taskbar shows or hides the speaker, as `taskbar.speaker`.
- **Sounds** has the scheme, Windows Default or No Sounds, as
  `effects.sounds`, and the events with a sound: Exit, Log off and Log
  on. The button with the arrow plays the sound of the chosen event; it is
  gray when the sound theme or a player is not installed.
- **Voice** lets the helper listen to the microphone, or not.

OK and Apply take the scheme and the speaker. The volume of single
speakers, other schemes and Browse are gray.

Properties of the desktop menu and Control Panel > Display open XP's
Display Properties, 404 by 455 pixels, drawn in the same way. It opens on
the tab that was open when it last closed, Themes the first time. Apply
and OK change the setting `wallpaper`, as `settings.set` does, and set
the scale of the output of the dialog with `output.configure` of the
core and in [`display.scales`](#system-settings), so that every look keeps
it. Cancel and the close button close it without a change:

- **Themes** shows the sample of the theme: the wallpaper with an active
  window and the Recycle Bin. Luna is the only theme, so the list,
  Save As and Delete are gray.
- **Desktop** shows XP's monitor with the chosen background, and the
  list Background: (None) and the PNG, JPEG and SVG files in `wallpapers/WindowsXP` of
  the XDG data directories, `theme/wallpaper/` and
  `/usr/share/backgrounds`, at most 20 of each directory,
  with arrows and a track that scroll it. A click on a row chooses it.
  Position places the picture: Center at its own size in the middle,
  Tile repeated from the top-left corner, Stretch over the screen out of
  its aspect ratio, and Fill, which XP lacks, over the screen at its
  aspect ratio with the overflow cut off, as Windows 7 names it. Fill is
  the default, so that Bliss keeps its shape on a wide output; XP's own
  default is Stretch. Color chooses the color of the desktop behind a
  centered picture, or without one, from a palette of twelve colors with
  XP's desktop blue first. Browse is gray: `chora-xp` has no file
  chooser yet. Customize Desktop is gray too.
- **Screen Saver** shows the monitor and XP's controls, all gray:
  `chora-xp` has no screen saver and no power settings.
- **Appearance** shows a sample with an inactive window, an active
  window and a message box on the color of the desktop. Font size is
  `appearance.text_size`, the text size of every look, under the names of
  XP: Normal (100), Large Fonts (125) and Extra Large Fonts (150). The
  style, the color scheme and Advanced are gray. Effects opens
  a small dialog with check boxes. "Animate windows" is `effects.motion`,
  the motion of the windows in every look; without it the two boxes under
  it are gray, the wobbly windows and the magic lamp, which are the
  setting `effects` of xp. The last one is dark mode.
- **Settings** shows the monitor with the desktop and a taskbar, and the
  name of the output. The slider of Screen resolution chooses the scale
  of the output, 200 %, 150 %, 125 % or 100 % from Less to More, and
  names the size that it gives, such as "1280 by 800 pixels". Color
  quality, Troubleshoot and Advanced are gray.

Log Off and Turn Off Computer open XP's dialogs in the middle of the
output, and the desktop behind them fades to gray in 1.5 seconds. Super+Shift+e
opens the Turn Off dialog too. It has the buttons Stand By, Turn Off and
Restart of XP; the Log Off dialog has Lock, in the place of Switch User since
chora has no second session to switch to, and Log Off. The dialogs are
modal: the start menu, the switcher and the system menu wait until
they close, and the method `start_menu` fails meanwhile. As on XP,
they have no default button: Return alone does nothing. Each button runs its command of the setting `session`
(D63). Without a command (`null`), Lock, Log Off, Restart and Turn Off run the
shared script `power.sh` with `lock`, `logout`, `restart` or `shutdown`, and a
notice says so when the script is not installed:

| Button | Default command | Without a command (`null`) |
|--------|-----------------|----------------------------|
| Turn Off | `null` | `power.sh shutdown` |
| Restart | `null` | `power.sh restart` |
| Stand By | `systemctl suspend` | disabled |
| Log Off | `null` | `power.sh logout`, which ends the login session |

Stand By is also disabled when the first word of its command is not on
the `PATH`. A command such as `loginctl terminate-session
$XDG_SESSION_ID` ends a login session. Cancel or a click
outside the dialog closes it, as does Escape. The buttons light up under
the pointer. Tab and the arrows light them up too, and Enter presses the
lit one; until then none is lit, so that Enter alone ends no session.

The method `restart` runs `chora-xp` again in the same process, with the
same arguments, and so reads the settings file again. The core keeps
the nodes of `chora-xp` for the grace time of `resume` (see
[API](api.md#ipc-methods)). The windows keep their places, desktops,
maximized state, full screen and stacking, and the opacity and effects that other
clients asked for. The current desktop stays, and its top
window gets the focus. So it is when `chora-xp` ends in another way and starts
again within the grace time: it writes each change into its nodes. A window
whose screen is away goes back to it when the screen returns on the same
connector.

Another client changes the opacity, the effects or the meta of an XP
window with an `update` of the surface or of its group `xp-win-ID`
(D58). `chora-xp` puts the opacity and the effects on the group, so the
frame looks the same as the window, and the meta on the node that the
client named, except the keys `xp` and `xp.kept`. The meta of a surface does not stay
over a restart.

Notifications and the assistant are blocks of their own, `chora-notify` and
`chora-assistant`, which the units `chora-xp-notify` and
`chora-xp-assistant` start with the folders of `assets/` (see their
sections). `chora-xp` shows no notifications and no paperclip. The balloon
of a notification does not put an icon into the notification area and plays
no sound; the blocks do not call each other.

The effects run in the plugin, which computes their meshes and
transforms at 60 Hz. The driver is `chora_kit::effects`, the same that
`chora-tiling` uses for the setting `effects`; each window manager sends
the meshes of its own windows as their owner:

- **Wobbly windows.** A dragged window bends like jelly: the point under
  the pointer follows it, the far side lags behind, and after the release
  the window shakes until it settles.
- **Magic lamp.** Minimize pours the window into its task button, and a
  click on the button pours it out again.

If frames get too slow because of `chora-xp`, the core drops its effects;
`chora-xp` then goes without them for 15 seconds. A drop of the effects
of another client changes nothing.

The default `bindings`, with the action of each:

| Binding | Action | What it does |
|---------|--------|--------------|
| `Alt+F4` | `close` | closes the focused window |
| `Ctrl+Escape` | `start` | opens or closes the start menu |
| Alt+Space | | opens the system menu of the focused window; `chora-xp` takes the key only while one of its windows has the focus |
| `Alt+Tab`, `Alt+Shift+Tab` | `{switch: next}`, `{switch: previous}` | open XP's switcher with the windows of the desktop, the most recent first. Tab chooses the next window, Shift+Tab the previous window. The release of Alt activates the chosen window. Minimized windows come last. Escape closes the switcher without a switch. xp emits the event `xp.switcher` with `shown`, `true` or `false`, when the switcher opens and closes; a client that holds `Alt+Escape` gives it up for that time with `input.ungrab`, and xp grabs the binding when it hears the core event `input.ungrabbed` for it (D117), whoever the holder is; xp does not wait or ask again on a timer, and the refusal of its first grab is not logged. |
| `Super` alone (`Super+Super_L`, `Super+Super_R`) | `tap` | opens or closes the start menu when it is pressed and let go. Any other key or button pressed with it cancels it |
| `Super+d` | `desktop` | shows the desktop: puts the windows of the desktop away; pressed again, brings the same windows back |
| `Super+space` | `launcher` | opens the launcher, the command of `launcher`, which is the Run box of the start menu |
| `Super+e` | `files` | opens the home folder in the file manager; when `file_manager` is not installed, a balloon says so and names one to install |
| `Super+question`, `Super+F1`, `Super+slash` | `keys` | open Help and Support on Keyboard shortcuts, a window of its own: a task pane of topics at the left and the page at the right. The table of keys is made from the bindings that `chora-xp` holds, grouped and one key cap per chord, so a key that another client holds is not listed. It names the lock, power, screenshot and volume keys. `Super+slash` has no row of its own. Escape closes the window. F1 is no binding of `chora-xp`: it reaches the focused window |
| `Super+comma` | `settings` | opens the Control Panel, and closes it |
| `Super+Shift+Escape` | `lock` | locks the screen with `power.sh lock` |
| `Super+Shift+e` | `power` | opens the Turn Off dialog with Stand By, Turn Off and Restart |
| `Super+Print`, `Print` | `screenshot` | takes a screenshot with the shared script `screenshot.sh`; a notice names the file |
| `Super+Shift+Print` | `screencast` | stops the screencast while one records, else asks a helper to record, as in the other looks |
| `Super+a` | `chat` | opens the chat (`chora-chat`), as on tiling |
| `XF86AudioRaiseVolume`, `XF86AudioLowerVolume`, `XF86AudioMute` | `{volume: up}`, `{volume: down}`, `{volume: mute}` | change the volume of the default sound output by 5% or mute it, through `wpctl`, and show the volume for 1.5 seconds as a notification that the next press replaces; the same keys work in tiling |
| `XF86AudioMicMute`, `XF86MonBrightnessUp`, `XF86MonBrightnessDown` | `microphone`, `{brightness: up}`, `{brightness: down}` | switch the microphone of the machine off or on, and change the brightness of the screen, as in every look |
| `Super+Alt+1` to `Super+Alt+4` | | the [give keys](#the-keys-and-doors-of-every-look); they are not in the setting |
| `Ctrl+Alt+Left`, `Ctrl+Alt+Right` | `{cube: left}`, `{cube: right}` | show the previous or the next desktop |
| `Ctrl+Alt+Shift+Left`, `Ctrl+Alt+Shift+Right` | `{carry: left}`, `{carry: right}` | the same, and take the focused window, or the dialog in use, along |
| `Super+BTN_LEFT` | `cube` | a drag over a quarter of the screen shows the next or the previous desktop |

The safety layer keeps only Ctrl+Alt with BackSpace, Escape, i and F1 to
F12, so the desktops take Ctrl+Alt with the arrows. Ctrl+Alt+i is the revoke
binding of [Safety layer](architecture.md#safety-layer). When another client
holds one of the four arrow keys, `chora-xp` binds `Super+Ctrl` with the same
arrow instead; a key that `bindings` moves has no such stand-in.

`chora-xp` exports methods for other clients (see
[Plugin methods](api.md#plugin-methods)). Those from `start_menu` to `starts_here`
answer with nothing. For a privileged one a caller on a client socket needs
`methods.privileged` besides `methods.call`; `window.give`, `settings.set`
and `settings.reload` are privileged too.

| Method | Parameters | Does the same as |
|--------|------------|------------------|
| `start_menu` | `open`: whether the menu should be open afterwards | a click on the start button of the first output |
| `minimize` | `surface` | a click on the task button of the active window |
| `restore`, `activate` | `surface` | a click on the task button: the window comes back, is raised and focused, and its desktop shows; `activate` without `surface` gives the keyboard to the topmost window, or to the desktop without one, as the construct asks when the person steps into a face |
| `restart` | none | `chora-xp` runs again and reads its settings file |
| `switch` | `step`: `next`, `previous` or `choose` | `Alt+Tab`, `Alt+Shift+Tab` and the release of Alt; the construct, which holds the key, asks for it over a face |
| `turn_to` | `desktop`: a number from 0 to 3 | a click on the desktop button; nothing while all outputs are virtual ones |
| `starts_here` | `token`: the activation token of a start | nothing by hand: the program list calls it, so that `chora-xp` knows how long the window with that token takes |
| `clock.step` | `ms`, and optionally `hold` | privileged; `choractl record` calls it for each frame: the menus, the tooltips and the effects take the time of the recording; the answer names the `parts` whose clocks go after it (see [Recording](api.md#recording)) |
| `window.move` | `surface`, `output`: the name of an output that `chora-xp` manages, and optionally `at`: a point of that output | privileged. A drag of the title bar onto that output: with `at` the middle of the title bar goes to that point, as after a drop there; else the window goes to the same place there, as far as it fits. The window is raised and focused; an unknown surface or output fails with code 1 |
| `windows.float` | `output`, a virtual output that `chora-xp` manages, and `on` | privileged. While `on`, the groups `xp-win-SURFACE` of the windows that show on the output have opacity 0, so the output shows the wallpaper, the icons and the taskbar without them; a node with opacity 0 still shows in a node texture, so the caller, such as the construct with its cube, shows each group on a plane of its own. Answers `output` and `windows`, the lowest of the stack first, each with `node`, `surface` and `rect`, its place on the output; the top 12 float. `chora-xp` emits the event `xp.floating` with the same data when the windows of a floating output change. A window that leaves the output, and every window when the output goes or `on` is false, gets its opacity back: the one that another client asked for it, else 1. The windows of all outputs land before a restart of `chora-xp`, and those of the outputs of a client when that client disconnects, so that no window stays hidden. Refused for a screen. The shape and the helpers are in `chora_kit::float`, for other window managers |
| `window.give` | `surface`, and `to`: a client name | a drag of the window out of the work areas: hands it to `to` (D55), and answers with its id |
| `settings.get`, `settings.set`, `settings.reload` | see [API](api.md#plugin-methods) | the dialogs and an edit of the file with `restart` |

| Option | Default | Meaning |
|--------|---------|---------|
| `--theme DIR` | `/usr/share/chora/flavors/xp/theme`, or `CHORA_XP_THEME` | the theme directory |
| `--config FILE` | `chora/chora-xp.yaml` in `$XDG_CONFIG_HOME` | the settings file |
| `--slow-motion FACTOR` | `1` | stretch the magic lamp, to show it slowly |
| `--output NAME` | all outputs | manage only this output; repeat for more |

`chora-xp` reads `chora/chora-xp.yaml` in `$XDG_CONFIG_HOME`, by default
`~/.config`, or the file of `--config`. Without a file, it uses its
default, `plugins/chora-xp/xp.yaml` of the source tree. The file holds
the settings of D62: `settings.set` and the dialogs change them at once
and write the file again, without its comments. Edits by hand apply with
the method `settings.reload` or `restart`. The default file lists every option; an option
that the file leaves out takes its default:

| Option | Default | Meaning |
|--------|---------|---------|
| `terminal` | `foot` | the terminal of Terminal at the top of the start menu, unless `programs.terminal` of the system names another; `CMD -e` runs the programs with `Terminal=true` |
| `launcher` | `fuzzel` | Run in the start menu, and All Programs when no desktop file lists a program. With `fuzzel` alone, Run is a box in the look of XP that lists the installed programs in the language of the session, sorted by name, the settings page of a program at the end; text that only a keyword of a program knows shows no row, and Return then runs the program or lists those that have it; text that matches no row finds programs by their keywords or runs as a command when its program is installed, and after any other text the list shows again under the row `Nothing found for "TEXT"`. Another command runs as it is |
| `file_manager` | `thunar` | the file manager of the places of the start menu and of the folder icons; `chora-xp` adds the folder to the command |
| `editor` | none | the shell command of the plain text editor: **Notepad**, the first program below the two pinned rows of the start menu and an entry of All Programs > Accessories. Notepad tries this command, then lowriter, mousepad, gedit, gnome-text-editor, kwrite, kate, xed, pluma, featherpad, leafpad, l3afpad and geany, and skips what is not installed. A terminal editor (nano, vim, `VISUAL`, `EDITOR`) never serves unless you set it here, for example `foot -e nano`; Notepad opens only a window of an editor with a window. When an editor is not installed, or ends with an error before it shows a window, the next one starts, and once its window shows a notice names the editor that serves and why the one before did not. An editor that ends without an error may hand its work to a running instance, so it has 30 seconds after its end to show a window; an editor that runs without a window is waited for. When none opens, a notice says Notepad cannot open. Without an editor with a window, Notepad stays in the menu and a click says "Cannot open Notepad: no text editor installed (for example mousepad)" and opens no window; the packages bring no text editor. The left column of the start menu is filled with Notepad and programs that do not run in a terminal and have no raw suffix in parentheses in their title. All Programs lists only desktop files whose program is installed |
| `programs` | none | the programs at the top left of the start menu below the two pinned rows, each with `title`, `command` and `icon`, the name of an icon of the icon theme |
| `clock_format` | `%-I:%M %p` | the clock of the taskbar, in the format of strftime, at most 64 characters |
| `wallpaper` | Bliss if installed, else Bløff | `picture`: `default`, `none` or `{file: PATH}` with an absolute path of a PNG, JPEG or SVG file; `position`: `center`, `tile`, `stretch` or `fill`; `color`: red, green and blue of the desktop |
| `tasks_per_output` | `false` | each taskbar lists only the windows of its own output; off, every taskbar of a screen lists all windows. The taskbar of a virtual output, such as a face of the cube of the construct, always lists only its own windows |
| `taskbar` | locked, on top, with the clock, with the pager | `locked`, `auto_hide`, `on_top` and `clock`, as Taskbar and Start Menu Properties; `speaker`, on without it, as Place volume icon in the taskbar of Sounds and Audio Devices; `pager: false` leaves out the buttons of the desktops next to the tray, which XP has not |
| `start_menu` | large icons, 6 programs, with a pause, the Control Panel as a link, no place hidden | `icons`: `large` or `small`; `count`: 0 to 30; `open_on_hover`; `control_panel`: `link`, a click opens its window, or `menu`; `hidden`: a list of `documents`, `pictures`, `music`, `computer`, `control_panel`, `help`, `search` and `run`, as Customize Start Menu |
| `effects` | all on | `wobbly` and `lamp`, as Display Properties > Appearance > Effects, and `sounds`, as Sounds and Audio Devices; `cube` of an older file is read and ignored |
| `bindings` | the keys of xp, see above | a key and its action, as in the other looks: `terminal` is not one for xp, but `launcher`, `keys`, `chat`, `lock`, `power`, `screenshot`, `close`, `{volume: up\|down\|mute}`, `{volume: {set: N}}` and `{cube: left\|right}` are, and so are the actions of xp itself: `files`, `desktop`, `tap`, `start`, `{switch: next\|previous}`, `{carry: left\|right}` and `cube` (with a pointer button). A binding to `terminal`, `run`, `give`, `drag` or `desk` is dropped with a warning, and so is `cube` on a key that is no pointer button, or a pointer button with another action. `settings.set` merges the map and `null` removes a key; `settings.reload` and `settings.set` grab the new keys at once |
| `test_accept_injected_keys` | `false` | for tests only: the bindings take the keys of `input.inject` as keys of the user (see [Injected keys](#injected-keys)) |
| `session` | see above | the commands of `turn_off`, `restart`, `stand_by` and `log_off`; `null` for none |

A `chora-xp.yaml` from before the split has the key `assistant`, which
`chora-xp` reads past (see [Keys that moved](#keys-that-moved)). Write
`assistant.enabled` to `chora-assistant.yaml` as `enabled`.

`settings.set` merges its object into the settings (see
[API](api.md#plugin-methods)), so a change of the wallpaper names only
what changes:

```bash
choractl call xp settings.set \
  '{"wallpaper": {"picture": {"file": "/usr/share/backgrounds/a.png"}}}'
```

To try the flavor from a source tree, start it nested:

```bash
cargo build --workspace
PATH=$PWD/target/debug:$PATH chora -- chora-xp --theme flavors/xp/theme
```

## Services

A service runs as a Quadlet unit with Podman, or in distrobox. It
connects to the IPC socket, appears as a Wayland client, or both. A
container mounts only its client directory, which `choractl clients
create NAME` makes (in Quadlet: `%t/chora/clients/NAME`). It sets
`CHORA_SOCKET` to the `ipc.sock` and `WAYLAND_DISPLAY` to the
`wayland.sock` in that directory. The directory of the core holds the
admin socket, so a container never mounts it (see
[API](api.md#client-sockets)). Through its `ipc.sock`, the container sees
and changes only its own nodes and the windows of its `wayland.sock`, and it
takes the keyboard only after a press of the user on it.
