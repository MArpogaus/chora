# chora

*chora is the space where forms appear.*

chora is a Wayland compositor without policy. It is a programmable scene, not
a desktop.

chora has no window manager, no layout, no keybindings and no look. The core
renders a small scene of primitives and offers one API. Plugins add all other
behavior. A plugin can supply a stacking desktop, a tiling workflow, or a view
that an agent arranges live by voice. Only a small safety layer is built in.

## Status

Pre-release. chora runs nested inside another Wayland session and as a
login session, and a reference plugin tiles the windows. An agent sees and
changes the screen through `choractl mcp`, after a grant of the user.
chora is no daily driver yet. The
[roadmap](https://marpogaus.github.io/chora/roadmap/) leads to 1.0: a daily
driver with a stable API. The API changes without notice before 1.0.

## The four looks

chora has no look of its own. Four plugins give it one. Each runs in
a window of its own host session, so you can try them without a login
session. [Known issues](https://marpogaus.github.io/chora/known-issues/)
lists what does not work yet.

| Look | What it is | Start |
|------|------------|-------|
| tiling | Tiles windows by tags and layouts, with a bar, a launcher and a key list; it starts its own bar and wallpaper. The look "Ink and Paper". | `chora -- chora-tiling` |
| xp | A stacking desktop with a taskbar, a start menu, wobbly windows and four desktops. Experimental. | `chora -- chora-xp` |
| mc | A voice-first page: one scene at a time and a margin column for the helper, notes and chat. Experimental. | `chora -- sh -c 'chora-notify & exec chora-mc'` |
| construct | A space with a polished floor. Windows stand in it as panes that you walk to. Experimental. | `chora -- chora-construct` |

All four share the same doors: a launcher, a key list and the safety
layer. The chat with a helper also needs `chora-assistant`, which the
sessions of the login screen start. Their keys differ in places; see the
known issues.

### Looks

Screenshots of build 7d90f049 from 2026-11-16, taken in a headless session
with software rendering. xp shows only its own fallback art.

| | |
|---|---|
| ![chora-xp: a terminal and an editor on the xp desktop; the editor is being dragged.](docs/img/xp.png) | ![chora-tiling: four terminals tiled, the bar on top.](docs/img/tiling.png) |
| xp: a terminal and an editor; the editor is dragged and bends. | tiling: four terminals in the fair layout. |
| ![chora-mc: a scene with a heading and text, a column at the right.](docs/img/mc.png) | ![chora-construct: three terminals as panes in a space.](docs/img/construct.png) |
| mc: one scene, with the column for the helper at the right. | construct: three terminals as panes, seen from a step back. |

## Install

Each [release](https://github.com/MArpogaus/chora/releases) has an RPM for
Fedora 44 and a package for Arch Linux, with SHA256 sums:

```bash
sha256sum -c --ignore-missing SHA256SUMS
sudo dnf install ./chora-*.rpm          # Fedora
sudo pacman -U ./chora-*.pkg.tar.zst    # Arch Linux
```

The login screen then shows the session "chora", with the tiling flavor,
and "chora (uwsm)" when [uwsm](https://github.com/Vladimir-csp/uwsm) is
installed. Every look locks the screen with swaylock and swayidle. The tiling
flavor also uses waybar, fuzzel, swaybg and kanshi. The RPM recommends them. On
Arch Linux, the package must wait for a Smithay that takes libdisplay-info 0.4;
the [install guide](https://marpogaus.github.io/chora/install/) has the command
for the optional programs.

[Flavors](https://marpogaus.github.io/chora/configuration/#flavors)
describes the sessions and the flavors. The packages also hold the voice
agent `chora-voice` with its user unit, and the experiments `chora-mc`
and `chora-construct`. chora-mc uses the fonts TeX Gyre Pagella, which
the packages hold, and Inter. The RPM recommends it. On Arch Linux, install
`inter-font`.

### Fedora Atomic and secureblue

On an image-based system, layer the RPM with `rpm-ostree`. Download the
RPM and `SHA256SUMS` from the release, then:

```bash
sha256sum -c --ignore-missing SHA256SUMS
rpm-ostree install ./chora-*.rpm
systemctl reboot
```

The layer takes effect after the reboot. A newer file needs
[other steps](https://marpogaus.github.io/chora/install/#packages). To start chora as a uwsm session
with the tiling flavor, choose "chora (uwsm)" on the login screen.

uwsm is not in Fedora 44, and the "chora (uwsm)" session shows only when
uwsm is installed. Without it, the session "chora" starts the tiling
flavor ([Sessions](https://marpogaus.github.io/chora/configuration/#sessions)).

## First start

1. Install the package and log out, or open a terminal inside a Wayland
   session.
2. Choose a look from the table above and start it.
3. Press Super+? for the key list, in every look. It names every binding
   of the look.
4. If a look blocks you, press Ctrl+Alt+Escape to reset the scene or
   Ctrl+Alt+BackSpace to quit chora.

The [install guide](https://marpogaus.github.io/chora/install/) covers
the packages, a build from source and the files that chora reads.

## Try it

Start chora with the tiling plugin inside a Wayland session:

```bash
chora -- chora-tiling
```

A window opens. The plugin follows the default keymap of the awesome
window manager:

| Binding | Action |
|---------|--------|
| Super+Return | start a terminal (foot) |
| Super+space, Super+r | start a launcher (fuzzel) |
| Super+a | chat with a helper |
| Super+Shift+c | close the focused window |
| Super+j, Super+k | move the focus to the next or previous window |
| Alt+Tab | go back to the window used before; more taps go further back |
| Super+1 to Super+9 | show a tag |
| Super+Shift+1 to Super+Shift+9 | move the focused window to a tag |
| Super+Shift+space | switch to the next layout |
| Super+s | show the settings; Super+Ctrl+r reads chora-tiling.yaml again |
| Super+Shift+Escape | lock the screen |
| Super+Shift+e | open the power menu |

`chora-tiling --print-config` prints all options and bindings. Write only
the options that you change to `~/.config/chora/chora-tiling.yaml`; a copy of
the whole output hides the new keys of the next version. GNOME keeps
Super for itself; there, set `modifier: Alt` in that file.

Nested, chora takes the keymap of the host session. `XKB_DEFAULT_LAYOUT`
sets another layout, for example `XKB_DEFAULT_LAYOUT=de chora --
chora-tiling`. The log names the layouts at the start.

The safety layer has fixed bindings: Ctrl+Alt+Escape resets the scene,
Ctrl+Alt+BackSpace quits chora, and Ctrl+Alt+F1 to F12 switch the VT.

To let an agent drive chora, grant it screenshots, input and program
starts, and add `choractl --name agent mcp` as an MCP server of the
agent:

```bash
choractl grant agent screen.capture input.inject activation.token
```

The agent can then put its own shaders and images, reserve a panel at the
edge of the output, wait for clicks and keys, and move the camera. With
`choractl run` it starts programs outside the core, and `choractl
restart` restarts the systemd unit of a plugin (D42).

To try the XP flavor, a stacking desktop with classic window chrome,
start `chora -- chora-xp`. From a source tree, put the binaries on `PATH`,
since the plugins start apps with `choractl run`, and point it at the
theme: `PATH=$PWD/target/debug:$PATH chora -- chora-xp --theme
flavors/xp/theme`.
Windows wobble while you drag them and minimize through a magic lamp.
Ctrl+Alt+Left and Ctrl+Alt+Right, or the desktop buttons 1 to 4 in the
taskbar, show the four desktops. Inside GNOME, which keeps
Ctrl+Alt+arrows and Super for itself, use the desktop buttons and the
start menu.

To log in to chora on real hardware, choose the session "chora" on the
login screen. It starts the tiling flavor with waybar and X11 support
through xwayland-satellite. The XP session on the login screen starts the XP
flavor.

Programs inside chora find its IPC socket in `CHORA_SOCKET`. For example, a
terminal in chora shows the scene with `choractl query`, and
`choractl events` prints the events.

Under [`examples/`](https://github.com/MArpogaus/chora/tree/main/examples)
live programs that drive the scene through that socket: the loader
prototype (`examples/loader`) flies a construct of views, HUDs and
shaders through the camera, and `examples/showcase` collects six small
apps: snake, pong, two text renderers, a shader card UI and a slide
deck.

## Documentation

The documentation lives in
[`docs/`](https://github.com/MArpogaus/chora/tree/main/docs) and on
<https://marpogaus.github.io/chora/>.

## Contributing

See [CONTRIBUTING.md](https://github.com/MArpogaus/chora/blob/main/CONTRIBUTING.md).

## License

GPL-3.0-or-later. See
[LICENSE](https://github.com/MArpogaus/chora/blob/main/LICENSE).

## Use of LLM Coding Tools

This project was developed with the help of LLM coding assistants. The
authors reviewed and take responsibility for all content.
