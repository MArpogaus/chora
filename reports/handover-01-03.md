# Hand-over, 3 January 2027

## Where it stands
- `dev` = a0bf4baea; its program is d37cf5417, one sentence of `docs/install.md` came after it. 33 groups of repairs from the review of 12-30 (65 faults) and from the test sessions, each through the whole CI.
- Tested: one full local round (94 steps, five tours, none red) on 9cac437ac. Three repairs came after it; for them the checks they can reach ran here, and the whole CI ran on d37cf5417. Each look three hours in one piece at
  1920x1200: 139,680 acts, no crash, no lost key, no lost window, no leak known (`reports/long-runs.md`; there on the code of the morning of 01-01).
  Killed, frozen, full disk, broken settings, lock screen: 180 sessions and 18 logins, no window closed, no saved work lost. Screens that come and go: about 29 random walks.
- Built on your word of 12-30: a second screen in construct and mc, all windows of construct at once (`Super+w`), the row "Text size", the
  four font files of mc in the package.
- Package: `chora-0.9.0-rc.4-1.7509.gd37cf5417.fc44.x86_64.rpm` (47 MB), built from d37cf5417; it updates the one before it in a clean Fedora 44, and all four looks
  start from it. Films of the same programs: tiling 3:53, construct 3:48, mc 2:23, xp 5:00, a window through all four looks 0:38; each act checked, none red.
- Simulated users, last word of each: **xp** Rolf and Ben (two screens) yes; Agnes (10 years of Windows XP) not yet: `Win+L` does not lock; the newcomer Vera not
  yet, "but it is close": the first word after the start of Inkscape goes into its picture. **tiling** the same Ben yes, at the desk and with the laptop alone. Una yes, two half days with docking.
  Beatrix yes: her letter died as she undocked, and after the repair it lived through five times out and in ("if Writer dies at the dock once more, my yes is gone").
  Jon yes, "with one habit: I save and close everything before I log out"; the question at Log out names it now, programs are not waited for. Milan (by keys) yes, "on trial
  for a week", after his sentence stayed whole. Rolf: yes to the
  way windows come ("I can live with this every day"), not yet for one thing: the large text size does not reach the programs.
  **construct** Hanna yes with a small reservation, Tomas and Mira not yet, with two screens "close". **mc** Paul yes: a late
  program had taken the words he typed on a page and cost him four lines of his account book. He did that day again after the repair, knowing of it, and his three files hold what he wrote.
  What he types on a page itself is still gone without a sign, since a page takes no text. Vera (67) yes, Karl yes, the newcomer Vera not yet (agenda, mail). Each is one simulated day, not a week.
- Persons with weak eyes chose the text size themselves. Yes in xp ("Extra large"), in mc on 1920x1200, and with "Large" in tiling, construct and mc on
  1366x768. With "Extra large" on 1366x768 yes in mc and in tiling. There Vera said "not yet" four times, each time for one thing that was then repaired, the last on 01-01 (the chat lay
  over a maximized window). Anton (61, cataract, 25 years of Windows, new to chora) said yes at once. Both name the same first wish: the list of all keys stays small, about 11 px (January).
  Not yet in construct on 1920x1200, only for the ways by mouse (question 3).
- Screens tried (headless): 1366x768 to 3840x2160, scale 1 to 2, text 100 to 150, two screens with different scales, docking: nothing cut or left out. Two
  faults of that round are repaired: the title of mc over its column, and Help of xp under the taskbar.
- Install: Fedora 44 yes: install, update with the session open, downgrade, removal. An image-based Fedora 44 in part: in a virtual machine without SELinux the package was layered and updated, each once. Not tried there: a first install that downloads what chora needs, `rollback`, and a login to chora. Arch no: its libdisplay-info 0.4 is newer than what the graphics crate of chora takes (0.3).
- Not tested by anyone: secureblue itself, a real login screen, a real screen or cable, a real graphics card, suspend, the microphone and brightness keys, a day of real work.

## First: the ZBook
1. Before the update: `cp -a ~/.config/chora ~/.config/chora-rc3`, then move `~/.config/chora/flavors` away. Remove mako if it is there only for chora.
2. Package. On secureblue or another image-based system, without chora in the image so far: `rpm-ostree install ./chora-NEW.rpm`; with an older chora layered (`rpm-ostree status` names it): `rpm-ostree install --uninstall=chora ./chora-NEW.rpm`. Then reboot. The way back should be `rpm-ostree rollback`; nobody tried it with chora. A plain
   install over the old one is refused there. On Fedora 44 with `dnf`: `sudo dnf install ./chora-NEW.rpm` updates, `sudo dnf downgrade` goes back. From source, in the clone on `dev`: `git pull`; `mv vendor
   vendor.old; mv .cargo/config.toml .cargo/config.toml.old`; in a Fedora 44 toolbox `sudo dnf install $(grep -vxE 'cargo|clippy|rust'
   dist/fedora-build-requires.txt)`; `cargo build --release`.
3. In each look, hands off: `tests/live-check.py`. The four tables tell what is slow there.
4. Start a terminal and the browser and type at once: does a letter get lost? This decides whether January begins with it.
5. By hand: close the lid (alone; docked; at login), pull the monitor with the lid closed, suspend on one monitor and resume on another, `Ctrl+Alt+F3` and
   back (no stuck key), do the windows return after the dock, `loginctl lock-session`, the microphone and brightness keys, "Open" in a program.

Start with **tiling**: it has the shared window code and the most rounds of users behind it. The voice agent does nothing at a locked screen since group 12
(tried with a real swaylock, orders before, during and after the lock).

## What will annoy first
- The program list: after the wheel a click can start another program (fuzzel 1.14 of Fedora 44). Type a part of the name, or install fuzzel 1.15.1
  (tried with chora from source, 6 of 6 right; Arch has it).
- A slow program: a window that comes 1 second or more after its start, while you type elsewhere, opens without the keyboard and marks itself; in
  tiling as a tag with a mark, in xp as a lit task button. Within the first second it takes the keyboard, so that you can type ahead into a terminal.
  Writer and Inkscape show a picture first: what you type in that moment, mostly one word, is lost; and when the picture stands 1 second or longer, the window after it takes the keyboard too (January, the plan is ready).
  If you waited, you get the window, however long it took. Go to a dialog of such a program and close it: you stay in that program. LibreOffice and Inkscape keep to it with each window; GIMP on a very slow start does not yet.
- A file manager, an editor with a window, a browser, a viewer for pictures and an agenda are not in the package: `docs/install.md` has one line that installs them.
- A look that cannot start shows a black screen and no word why. Ctrl+Alt+F3, move `~/.config/chora` away, log in again. The last known way into it, one own style in the settings
  of mc, is repaired; about 1950 other files, each with one setting, keep no look from starting (about 475 of them were refused, with a message).
- tiling: fewer than 9 desktops (`tags: 5`) without other `bindings` is refused, and with it the whole settings file; the notice says why.
- Lock the screen: `Super+Shift+Escape` in every look. `Win+L` does nothing in xp; `bindings: {Super+l: lock}` in `chora-xp.yaml` makes it lock.
- One keyboard layout for all keyboards; a change of it needs a new login.
- Windows of GTK programs keep their own text size. `gsettings set org.gnome.desktop.interface text-scaling-factor 1.25` makes them larger, in every desktop of yours. xp speaks English in a German session.
- The notice of a screenshot is gone after 6 to 10 seconds.
- `display.scales` goes by the name of the connector, not by the monitor.
- An older chora refuses a `settings.yaml` with `display:` or `text_size`; a saved setting drops the comments of the file.
- The rest: open list in `PLAN.md`, `tools/swarm/findings/january.md`.

## Decided by the session, tell me if it is wrong
- The voice agent hears nothing and does nothing at a locked screen.
- In construct a new window leaves the keyboard with the window that you clicked. Before, it gave the keys to the walk (decision D116 of an earlier
  session), and who typed on lost the words and walked the camera away.
- In construct a window always gets a pane; "No room in view" is only for the overlay.
- Retired keys of rc.3 are ignored and named in a notice.
- tiling: a window that comes late goes behind all others, also with `new_window: master`; that is the default, so nothing tells whether you chose it. mc: who goes to a
  window with an open dialog comes to the dialog first.
- The rule of 1 second above, in all four looks. It was 3 seconds until 12-31: LibreOffice needs 1.5 s here, and two simulated users lost 12 of 14 words to it.
- tiling: when a monitor goes, the window with the keyboard comes to the front of the other one. With the monitor back all lies as before, films too.
- The settings open in nano where `EDITOR` is not set, before vi.

## Questions, answers wanted
On 01-03 they come as dialogs, a few at a time; this list is for reading up.
0. The most wanted: the row "Text size" changes the looks, not the text inside programs. For Rolf (tiling) and Paul (mc) this alone is now the first reason
   for "not yet". It could also set the size of GTK programs (`text-scaling-factor`, Firefox follows too). The price: the value then holds in GNOME as well.
   Recommended, with a line under the row that says so.
1. Nothing in a face of the cube says how to get out. Four seconds of "Alt+Esc Step back" on entering? Recommended.
2. The voice agent listens from login on, once you switched it on. Or asleep until its name or its key? A mute does not hold over a logout.
3. Construct: a full-screen window shows no way out to other programs. A small sign at the edge? Recommended: it decided Vera's "not yet" three
   times. The other half of it: no door leads to the settings by mouse (29 actions until Vera found the text size, 2 clicks in mc). A door in the bar?
4. Construct: a click on a window always goes into it? Two users expected that.
5. `docs/rig.md` describes `tools/rig`, which is in no commit. Delete the page?
6. Does the daily judge go on?
7. xp: the paperclip lies over the controls of programs (zoom, scroll bar); Rolf and Ben named it in every round. Let it step aside there, as it
   does for a film? Recommended; not done, as xp is frozen.
8. Construct: after a window closes, back into the window used before? Recommended. Today the person stands outside, and who types on loses the words:
   Tomas 8 of 8, although the strip "Enter Fly in" shows. He calls it the one thing between him and a yes; Mira stood outside 9 of 9 times.
   The draft is ready on the branch `swarm/construct-back`; it does not go to `dev` before your yes. Its price: a terminal that runs `less` closes on a typed "q".
9. Docked with the lid closed, all windows are on the monitor. The lid opens, and those that began on the laptop go back to it at once. Meant so, or only
   when a monitor comes back?
10. The core could draw nothing while nothing changes: 2 to 7 % of a processor became 0.3 to 1.4 % here (`reports/design-sleep-at-rest.md`, branch `swarm/render-sleep`).
   The plan had left this out ("render on demand"), and work on the drawing waits for the numbers of the ZBook; the draft went beyond that, and nothing more
   happens on it. Try it on the ZBook in January if the live check shows a processor that is too busy at rest? Recommended: only then.
11. Two looks, each on a screen of its own (`--output`), and one screen goes. Tiling gives its windows to the other look at once, and they stay there. xp and mc keep
   theirs: they are back in place when the screen is back, as after a monitor slept, but with the cable pulled for good they show nowhere. Like tiling, or as now? A draft for
   the first is ready (`tools/swarm/repair/question-11-cable.patch`). Recommended: in January a third way, they go to the other look and come home with the screen.
   Who runs one look on all screens never meets this.

## January, in this order
1. What the four tables of the ZBook show as slow.
2. Text typed while a program starts goes to its window, if step 4 on the ZBook loses letters (`reports/design-typed-at-a-start.md`).
3. Structure (decided 12-26): the stacking seam inside xp, one command for windows in every look (`window.set`), the kit in its own folder.
4. `tools/swarm/findings/january.md`.

## One command that only you can run
You allowed on 12-30 that the `swarm/*` branches go at the end. This session may push but not delete (GitHub answers 403). All 58 are saved on `claude/session-log` in
`archive/swarm-drafts.bundle.gz`, tried by fetching them back. In your clone; it keeps the two that wait for your answer (`construct-back`, `render-sleep`):

```bash
git push origin --delete $(git ls-remote origin 'refs/heads/swarm/*' | cut -f2 | grep -v -e construct-back -e render-sleep)
```
