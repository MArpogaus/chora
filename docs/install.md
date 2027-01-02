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

Then log out. The login screen offers four sessions: "chora" is the tiling
look, "chora (Windows XP)", "chora (mc)" and "chora (construct)" are the others.

With `dnf` and `pacman`, the same command with a newer file updates chora; log
out and in to run it. `sudo dnf downgrade ./chora-OLD.rpm` goes back,
`sudo dnf remove chora` removes it. In the home stay `~/.config/chora`, `~/.local/state/chora`, and of
the voice agent `~/.config/containers/systemd/` and
`~/.config/systemd/user/graphical-session.target.wants/chora-voice.service`.
Older versions brought `texlive-tex-gyre`, which chora needs no more:
`sudo dnf remove texlive-tex-gyre`.

On an image-based system, `rpm-ostree` refuses a newer file beside the old
one, and an upgrade of the system leaves chora as it is. To update, change the
old one for the new one, then reboot:

```bash
rpm-ostree install --uninstall=chora ./chora-NEW.rpm
systemctl reboot
```

The system before stays in the list of `rpm-ostree status`. The command to go
back to it is `rpm-ostree rollback`; nobody has tried it with chora yet.

The package installs the core `chora`, the tool `choractl`, the plugins
and the session files. It also holds the voice agent `chora-voice` and
the experiments `chora-mc` and `chora-construct`.

## Other programs

The packages require these programs, which the package manager installs:

- fuzzel 1.11 or later: the launcher of the tiling look; 1.11 is the
  first version with mouse selection. Take 1.15.1 or later if you can: in
  older ones a click after the wheel can start the wrong program.
- fontconfig: chora-mc looks up its font faces with it.
- on Arch Linux also foot, waybar and jq: without them the tiling look has no
  terminal and no bar. The RPM recommends them.

Every look locks the screen with swaylock, and by itself with swayidle: after
5 minutes and before sleep. swaylock has to be 1.8 or later: older ones do
not say when the screen is locked, and nothing locks.
The tiling look also starts waybar, fuzzel, swaybg, kanshi and foot. The RPM
recommends all but fuzzel.
The terminal of the tiling look and of chora-mc needs foot 1.26 or later:
older versions do not know the sections for the colors of the themes.

`dnf` installs all that the RPM recommends. pacman installs no optional
program by itself. This command installs them all:

```bash
sudo pacman -S --asdeps uwsm swaybg swayidle swaylock kanshi \
  grim slurp wf-recorder wl-clipboard libnotify xdg-utils xwayland-satellite \
  xdg-desktop-portal-wlr xdg-desktop-portal-gtk inter-font ttf-dejavu \
  ttf-jetbrains-mono python pipewire podman bubblewrap
```

`pacman -Qi chora` says what each of them is for.

[uwsm](https://github.com/Vladimir-csp/uwsm) is optional. The session
"chora (uwsm)" shows on the login screen only when uwsm is installed.
uwsm is not in Fedora 44; there the session "chora" is the way in.

chora-mc uses the fonts TeX Gyre Pagella, which the packages hold, and
Inter. On Arch Linux, install `inter-font`.

chora-assistant falls back to the DejaVu faces Sans, Serif and Sans
Mono when a look names no font. The RPM recommends `dejavu-sans-fonts`,
`dejavu-serif-fonts` and `dejavu-sans-mono-fonts`; on Arch Linux,
install `ttf-dejavu`.

### What you install by hand

The packages choose no program for you where many serve. Install these
yourself:

| Program | Without it |
|---------|------------|
| a file manager; xp starts `thunar` unless `file_manager` in `chora-xp.yaml` names another | My Documents, My Computer and `Super+e` of the xp look open nothing; a balloon says so |
| a text editor with a window, for example `mousepad`; the setting `editor` of the xp look names another | Notepad of the xp look does not open; a balloon says so. It never opens a terminal editor by itself |
| a web browser, for example `firefox` | a link opens nothing |
| an image viewer, for example `ristretto`, and the program `file`, which a small system lacks | a picture does not open; without `file` it can open in the browser |
| a polkit agent, for example `lxqt-policykit` or `mate-polkit` | no window asks for the password of an administrator: mounting an internal disk or installing a package from a window is refused. chora cannot see this and shows no notice |
| `gnome-keyring` | Flatpak programs cannot keep their logins |
| `wf-recorder` | the screen does not record; a notice says so |

The RPM recommends the next ones, so `dnf` installs them with chora. Install
them by hand on Arch Linux, or when you switched the recommended packages off:

| Program | Without it |
|---------|------------|
| `swayidle`, `swaylock` | a closed lid opens to your windows, and Lock does not lock; a notice says so |
| `slurp` | no picture of an area of the screen; a notice says so |
| `grim` | no picture of the screen at all; a notice says so |
| `wl-clipboard` | the picture is in its file, not in the clipboard |
| `foot` | no terminal in the tiling look and in chora-mc |
| `waybar`, `jq` | no bar in the tiling look |
| `xwayland-satellite` | X11 programs do not start |
| `xdg-desktop-portal-wlr`, `xdg-desktop-portal-gtk` | no shared screen in a call, and no window to choose a file in Flatpak programs |

```bash
# Fedora
sudo dnf install thunar mousepad firefox ristretto file lxqt-policykit gnome-keyring wf-recorder
# Arch Linux
sudo pacman -S thunar mousepad firefox ristretto file lxqt-policykit gnome-keyring wf-recorder
```

On an image-based system, `rpm-ostree install` takes the place of
`sudo dnf install`. A polkit agent starts at the next login.

## Optional user import

The XP look can use pictures and fonts that you install yourself in the
XDG data directory. chora does not ship them. Without them, the look
falls back to its own art. [Configuration](configuration.md#flavors)
lists the folders.

## Build from source

You need Rust and the headers of the system libraries. `rustup` (on Fedora
`sudo dnf install rustup`, then `rustup-init`) fetches the Rust of
`rust-toolchain.toml` at the first build. The headers on Fedora are the packages of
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

To build the RPM, take a clone with its whole history:

```bash
sudo dnf install rpm-build $(cat dist/fedora-build-requires.txt)
cargo install --locked cargo-generate-rpm
dist/build-rpm.sh    # writes to target/rpm
```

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
