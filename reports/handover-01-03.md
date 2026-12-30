# Hand-over, 3 January 2027 (draft of 12-30)

## Where it stands
- `dev` = 9f90837cf, frozen on 12-30 but for repairs. Its own CI is green: ci, gates (the five tours at 1920x1200 in them), pre-commit, docs.
- Long runs of random use with this code, 35 to 40 minutes a look at the size of the ZBook: tiling 140, xp 119, construct 97, mc 104 rounds, none red.
- The package (Fedora 44) installs on a clean system and starts all four looks.
- Films from this code, recorded in Fedora: tiling 3:50, xp 4:59, construct 3:35, mc 2:22, one window through all looks 0:38. No red act, no
  flash, no black frame. Sent on 12-30.
- 28 simulated users in seventeen rounds. **None has said yet: from Monday on, every day.** Most of what decided them is repaired. Still
  open: a view of all windows at once in construct (Emil; needs a design and your word).
- Ivo, Runa, Jonas and Nora said no because text typed right after a start was lost. Measured on 12-30: a terminal takes the letters 40 to
  120 ms after the key (construct with windows open: 270 ms), a GTK window after 200 ms. Their tool typed whole words at once, sooner than
  a hand. It stays real for programs that open slowly. Design ready, nothing built: `reports/design-typed-at-a-start.md`.
- Not tested by anyone: a real screen, a real graphics card, suspend, the microphone and brightness keys, a day of real work.

## First: the ZBook
1. In the clone, on `dev`: `git pull`. Move a stale vendor folder away: `mv vendor vendor.old; mv .cargo/config.toml .cargo/config.toml.old`.
2. In a Fedora 44 toolbox: `sudo dnf install $(grep -vxE 'cargo|clippy|rust' dist/fedora-build-requires.txt)`, then `cargo build --release`.
3. In each look, hands off: `tests/live-check.py`. The four tables tell what is slow there.
4. Start a terminal and the browser and type at once: does a letter get lost? This decides whether January begins with it.
5. By hand: the microphone key and both brightness keys, "Open" in a program (does the dialog float?), closing the lid, a second screen.

Start with **tiling**: it has the shared window code and the most rounds of users behind it.

## What will annoy first
- Typing before the window of a slow program (browser, office) is there: the letters land in the old one. Wait for the window.
- A second screen is black in construct and mc. tiling and xp use both.
- Window titles say "foot" where the lists say "Foot (Terminal)".
- The notice of a screenshot is gone after 6 to 10 seconds.
- A tile that grows in tiling shows its old picture beside the new one for about 0.3 s. Meant (12-24), but look at it on a real screen.
- The rest: open list in `PLAN.md`.

## Questions, answers wanted
1. Construct and mc leave a second screen black: fine for now?
2. The font of mc pulls 330 MB into the package. Ship its four files instead (under 1 MB, the licence allows it)? Recommended.
3. Nothing in a face of the cube says how to get out. Four seconds of "Alt+Esc Step back" on entering? Recommended.
4. The voice agent listens from login on. Or asleep until its name or its key?
5. My Computer opens nothing without a file manager. Does the package recommend Thunar?
6. Does the daily judge go on after today?

## January, in this order
1. What the four tables of the ZBook show as slow.
2. Text typed while a program starts goes to its window, if step 4 on the ZBook loses letters.
3. Structure (decided 12-26): the stacking seam inside xp, one command for windows in every look (`window.set`), the kit in its own folder.
4. Windows that made way for the cube go back when it closes.
