# Install

chora is pre-release. The API changes without notice before 1.0.

## Packages

Each [release](https://github.com/MArpogaus/chora/releases) has an RPM for
Fedora 44 and a package for Arch Linux, with `SHA256SUMS`.

```bash
sha256sum -c --ignore-missing SHA256SUMS
sudo dnf install ./chora-*.rpm          # Fedora
sudo pacman -U ./chora-*.pkg.tar.zst    # Arch Linux
```

**Arch Linux must wait.** Arch has libdisplay-info 0.4, and the library
Smithay, which chora is built on, takes only versions below 0.4. Until Smithay
takes 0.4, pacman refuses the package, and a build from source fails.

On an image-based system, layer the RPM and reboot:

```bash
rpm-ostree install ./chora-*.rpm
systemctl reboot
```

The package installs the core `chora`, the tool `choractl`, the plugins
and the session files. It also holds the voice agent `chora-voice` and
the experiments `chora-mc` and `chora-construct`.

## Other programs

The packages require these programs, which the package manager installs:

- fuzzel 1.11 or later: the launcher of the tiling look; 1.11 is the
  first version with mouse selection.
- fontconfig: chora-mc looks up its font faces with it.
- on Arch Linux also foot, waybar and jq: without them the tiling look has no
  terminal and no bar. The RPM recommends them.

Every look locks the screen with swaylock, and by itself with swayidle: after
5 minutes and before sleep. Without them a closed lid opens to your windows.
The tiling look also starts waybar, fuzzel, swaybg, kanshi and foot. The RPM
recommends all but fuzzel.
The terminal of the tiling look and of chora-mc needs foot 1.26 or later:
older versions do not know the sections for the colors of the themes.

`dnf` installs all that the RPM recommends. pacman installs no optional
program by itself. This command installs them all:

```bash
sudo pacman -S --asdeps uwsm swaybg swayidle swaylock kanshi mousepad \
  grim slurp wf-recorder wl-clipboard libnotify xdg-utils xwayland-satellite \
  xdg-desktop-portal-wlr xdg-desktop-portal-gtk inter-font ttf-dejavu \
  ttf-jetbrains-mono python pipewire podman bubblewrap
```

`pacman -Qi chora` says what each of them is for.

Notepad of the xp look opens a text editor with a window, for example
mousepad (recommended by the packages); it never opens a terminal editor
unless the setting `editor` names one. On Arch Linux: `sudo pacman -S
--asdeps mousepad`.

[uwsm](https://github.com/Vladimir-csp/uwsm) is optional. The session
"chora (uwsm)" shows on the login screen only when uwsm is installed.
uwsm is not in Fedora 44; there the session "chora" is the way in.

chora-mc uses the fonts TeX Gyre Pagella, which the packages hold, and
Inter. On Arch Linux, install `inter-font`.

chora-assistant falls back to the DejaVu faces Sans, Serif and Sans
Mono when a look names no font. The RPM recommends `dejavu-sans-fonts`,
`dejavu-serif-fonts` and `dejavu-sans-mono-fonts`; on Arch Linux,
install `ttf-dejavu`.

## Optional user import

The XP look can use pictures and fonts that you install yourself in the
XDG data directory. chora does not ship them. Without them, the look
falls back to its own art. [Configuration](configuration.md#flavors)
lists the folders.

## Build from source

You need the Rust toolchain of `rust-toolchain.toml` and the headers of
the system libraries, on Fedora the packages of
`dist/fedora-build-requires.txt`:

```bash
sudo dnf install $(grep -vxE 'cargo|clippy|rust' dist/fedora-build-requires.txt)
```

On an image-based system, run this and the build in a toolbox of the same
Fedora release (`toolbox create`, `toolbox enter`). The binaries run on the
host, which then needs the libraries themselves:
`ldd target/debug/chora | grep "not found"` prints nothing when all are
there.

```bash
cargo build --workspace
PATH=$PWD/target/debug:$PATH chora -- chora-tiling
```

Put the binaries on `PATH`. The plugins start programs with
`choractl run`.

## Files that chora reads

| Path | Holds |
|------|-------|
| `~/.config/chora/chora-tiling.yaml` | options and bindings of the tiling look |
| `~/.config/chora/chora-notify.yaml` | options of the notifications |
| `~/.config/chora/chora-assistant.yaml` | options of the voice HUD and chat |
| `~/.config/chora/clients.yaml` | names and grants of client sockets |
| `~/.config/chora/views/` | views; `login.yaml` loads at each login, for example the settings of the touchpad |

`chora-tiling --print-config` prints every option. Write only the options
that you change to the file. A copy of the whole output also holds the list
`bindings`, which replaces the keys of the look, so that the new keys of the
next version do nothing. The full list is in
[Configuration](configuration.md).

## First start

Inside a Wayland session, chora opens as a window:

```bash
chora -- chora-tiling
```

Use `XKB_DEFAULT_LAYOUT=de` to set another keyboard layout. On the login
screen, choose a session instead. The safety layer has fixed keys:
Ctrl+Alt+Escape resets the scene, Ctrl+Alt+BackSpace quits chora and
Ctrl+Alt+F1 to F12 switch the VT.
