# Shared settings, drawn by each view (draft 12-25)

**Built 12-25, with these changes to the draft below:** four rows (Look, Sound, Clock, Window motion). Super+comma opens
them in every view. In mc they stand in the margin column with a door "Settings", not on a page of their own. In tiling the
last line of the card opens the file. In xp the key opens the Control Panel of the Start menu, and Effects has the boxes for
motion and dark mode; the clock has no control there, as XP had none in Date and Time. Open: the terminal row (owner).

Owner 12-24: "have the share settings with "control pandel" like dialogues for all views after" and "yes, each view draws
the shared settings in its own style". Rules that hold: D62 (one door per file), D73 (no theme system), D93 (one schema of
the shared sections in chora-kit).

## What is there today
- System file `chora/settings.yaml` (crates/chora-kit/src/system.rs) with one value, `appearance.dark`. Every view follows it.
  One door: `system::set`, `choractl set`, the tool of the helper; the event `setting.changed` makes the views read it.
- Volume lives in the sound server; the kit has the reader and the setter (volume.rs).
- The same thing stands in the file of each view: the terminal command (construct, xp), the launcher command (construct, xp),
  the clock format (xp, mc three times), the effects (tiling, construct, xp as switches), the modifier (tiling, construct).
- Panels: xp has the dialogs of XP. tiling opens its file in an editor (the settings door). mc and construct have none.

## Content: six rows, one list in the kit
| Row | Kind | Value | Kept in |
|---|---|---|---|
| Look: light, dark | choice | `appearance.dark` | system file, exists |
| Volume, mute | slider with a switch | sound server | volume.rs, exists |
| Microphone, mute | slider with a switch | sound server | volume.rs |
| Clock: 24 hours, 12 hours | choice | `clock.hours` | system file, new |
| Window motion | switch | `effects.motion` | system file, new; off means no wobble, no lamp, no cross-fade |
| Terminal program | choice of the installed ones | `programs.terminal` | system file, new |

The kit gives the rows: words in both languages, the kind, the value, and `set(row, value)` through the one door. It has no
colour, no size and no node. A view that has a value of its own for one of these keeps it as an override in its file, so
that no file breaks; the default files lose the line.

## Each view draws it
- mc: a page "Settings" in the hub style, rows as in the lists of the other pages, no box.
- construct: a glass card at the place of the start card, opened with a key and from the start card.
- tiling: a card in the style of the key list; the door in the bar opens it, "Edit the file" stays as its last row.
- xp: nothing new to draw first. Display Properties, Taskbar, Sounds and Date and Time write the shared values. The Control
  Panel window comes later (owner).

## Order
1. kit: the new values in the schema, the list of rows, the door; unit tests for each row and for a broken file.
2. xp dialogs write the shared values (Date and Time, Effects). No visible change.
3. tiling, then mc, then construct: a red gate cell each ("the settings open by a key and by a door, dark changes every view").
4. looks-F1 (the double follow_system) goes with step 1.

## Not in it
Bindings, programs of the start menu, wallpaper and presets: they differ per view on purpose. No search, no tabs.

## Questions for the owner
1. Are these six rows the right ones? 2. A key for it: Super+comma in every view (no view binds it today).
