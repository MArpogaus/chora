# Area desk: the package, the documents, the words, small things of every look

From the session `install` (rc.4 as an RPM in clean containers) and others. In this order, a commit each:

1. **tests/live-check.py aborts beside a session from the package** ("choractl is connected from another program"): it calls `choractl --name live-check`. This is the owner's first step on
   3 January, so try it in a session whose programs come from another folder than the clone.
2. **An old settings file kills the new keys without a word.** `chora-tiling --print-config` of rc.3 saved as the file replaces the whole map of keys. No new syntax. A notice when the file sets
   `bindings` and lacks keys of today's defaults: which look, how many keys, where the file is; once for each file and version, not at each login. A refused file shows a notice in every look
   as in mc (construct and others tell only the journal), with the key and the line. README and docs: keep only the lines that you change. CHANGELOG, "Breaking".
3. **Arch.** jq and the other needed programs are missing in README and docs/install.md: a login by the book has no bar. Let `depends` hold what a look cannot start without, and give one full
   command for each system in one place, with what does not work without which program. libdisplay-info 0.4 of Arch: see whether the pinned smithay-drm-extras builds with the crate 0.4.0
   without a fork (a version of the crate in Cargo.lock); if not, say plainly in the documents that Arch must wait, and bound the version in `depends`.
4. **construct, German: "Zeile anklicken oder Tasten drücken." runs under the key "Super"** on the start card (start.rs:208 footer()). Red: for each language the text ends before the caps begin.
5. **German is half done**: mc has English rows beside German ones (keys.rs:151 and :352, region/items.rs:484, collectors/morning.py:138), the clock of tiling says "Wed 30 Dec"
   (waybar/config.jsonc:156; `{:L%a ...}`), xp has "My Documents" and "Recycle Bin" beside a German balloon (names of XP in German: "Eigene Dateien", "Papierkorb"; the look itself is frozen,
   so words only where the art allows).
6. **tiling: `~/.config/swayidle/config` of another desktop** also runs and locks after its own time. Look at `flavors/shared/idle.sh` on origin/swarm/session first: every look uses that now.
7. **The picker of screen sharing** is fuzzel's bare default (dist/portal/xdg-desktop-portal-wlr, `chooser_cmd`): the look's own config, wide enough for the names.
8. **mc at 1366x768**: the line above SETTINGS strikes through the second line of a notice (region.rs, the rows are shed one too late).
9. **An open key list or settings card stays where it was when the scale changes** (tiling and construct; mc is right).
10. Small: the RPM owns its folders (43 stay after a removal); screenshot.sh takes the folder of user-dirs.dirs as chora-kit/src/xdg.rs does; the voice README creates the folder before
    the link; no "Change failed" in the bars when `wpctl` only hangs (volume.rs:193); no WARN at each login when the startup command ended with 0.

`swarm/session` changes the package and the session scripts too (font files of mc, hints for missing programs, idle.sh); `swarm/text-size` changes the bar and the cards. Look at both branches
before you touch the same place, and keep your hunks small.
