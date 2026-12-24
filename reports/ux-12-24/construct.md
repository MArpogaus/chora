# Review of `construct`

Pictures: S = construct/shots (own captures), F = construct/f (film; sNNN = second N-1). Rules: CS = /home/user/wt/fix/docs/construct-style.md, DP = design-principles.md, CM = cube-modes.md, CFG = configuration.md, HUD = hud.md (same folder).

## 1. Verdict

The space is intact: it stands still, only the camera moves, panes make way, and doors, hints, start card and question share one glass. The surfaces around it have drifted: notices, launcher and power menu are foreign boxes, and hints and key list name wrong keys. The cylinder is the weakest step: a first-time viewer sees unmarked cards.

## 2. Broken rules

1. **Notices are not construct any more.** Opaque card, near-black border, 10 px padding, 14 px close button, bottom right; it covers pane and face labels. S/walk-13-question-notice-1x.png, S/cube-08-back-1x.png, F/s028.png. CS:179, DP:131 (24 px target). e6ddcf233 replaced the glass line under the island without a recorded decision that I found. Fix: glass card under the island, 24 px close target. M. SEEN.
   - Shipped sessions do not even get this look: /home/user/wt/fix/flavors/construct/chora-construct-notify.service:7 passes no `--look`; only the demo does. Fix: pass both looks. S. INFERRED.
2. **Programs and Power open raw fuzzel**: cream box, monospaced, black border. S/walk-16-programs-1x.png, S/walk-15-power-1x.png. CS:179, DP:120. mc themes its own (`menus.rs`), construct does not. Fix: generate a construct theme the same way. M. SEEN.
3. **The key list is wrong.** Walking after a step out of a pane, it omits W A S D, Return and Tab, though D walks; in a face it lists the walk keys. The footer says "Only the keys that work now are listed." S/keys-03-help-1x.png, S/keys-03b-after-list-d-1x.png, S/cube-05-keys-in-face-1x.png. CS:232-235. Probably dc532d602. Fix: choose rows by where keys go now. S. SEEN (that walk keys are dead in a face: INFERRED).
4. **No visible way out of a pane or face**, at entry, at rest or with the pointer low. S/walk-03-flown-1x.png, S/walk-05-flown-low-1x.png, S/cube-04-in-face-rest-1x.png. DP:84, CS:231, CM:102. Since d68c6dc96; see 4a. S. SEEN.
5. **With a cylinder ahead, the bar names cube acts** (`Step in`). F/s144.png, S/cube-10-cylinder-cube-1x.png. With no cube, there is no hint at all: S/cyl-03-cylinder-low-1x.png. After a terminal took a seat, `Alt+Escape` flew into the XP face, in both runs: S/cube-12-cylinder-back-1x.png (cause not traced). CS:196, DP:65. Fix: a cylinder hint set; `Alt+Escape` never steps in. M. SEEN.
6. **The island in a pane is illegible**: word 2.4:1, dot 1.0:1. S/walk-04-flown-rest-1x.png. DP:130, CS:189. Since ec4806a4f. Fix: strong tint, no opacity. S. SEEN.
7. **Questions use internal words**: "Shall I run cube open of the plugin construct: back true, faces 4?" F/s028.png. DP:98; the default is in docs/voice.md:670. Fix: a plain prompt per exported method. M. SEEN.
8. **Names differ**: panes `mc`, `tiling`, but face `XP 4`; `Foot` or `Terminal`; the window list says `foot`. F/s057.png, S/walk-09-window-list-1x.png. CS:250-254; list known as co-17. Fix: one name function everywhere. S. SEEN.
9. **The island has the long panel shadow**, a grey smudge about 70 px high in light. S/walk-07-one-pane-rest-1x.png. CS:186. Fix: capsule shadow in chora-assistant `glass.rs:125`. S. SEEN.
10. **Overlaps.** The paperclip covers `Esc Close` of the key list (S/cube-05-keys-in-face-1x.png); the chat covers the end of the hint bar (S/cube-10-cylinder-cube-1x.png). CS:205-219. Fix: hide the figure under the list; centre hints in the free width. S. SEEN.

## 3. Polish

1. Empty cylinder seats: contrast about 1.1:1 light, 1.2:1 dark, no word. S/cyl-01-cylinder-1x.png, F/s144.png. Add an edge and "Empty seat" on the front one. S. SEEN.
2. In the film, mc disappears behind the cylinder except for a sliver. F/s144.png. Let panes make way, as for the cube (CM:368). M. SEEN.
3. Pane pills span the pane (342-532 px) beside a 90 px one. S/walk-08-three-panes-1x.png, F/s163.png. Always hug the text, at most 320. S. SEEN.
4. Stood back beside a pane, the bar has 6 hints, 1036 of 1280 px. F/s057.png. Join the turns: `Ctrl Alt ← → Turn`. S. SEEN.
5. A click on `Volume 50%` mutes at once, as CFG documents, but the word promises a level. S/walk-14-volume-1x.png. Open the planned slider. M. SEEN.
6. Dark switch: the island flips in one frame, the rest fades over 0.6 s. t_dark.png in my folder. Fade together. S. SEEN.
7. Question detail: the wrapped half of one line is dimmed. F/s172.png. Dim by source line (`card_glass.rs:56`). S. SEEN.
8. Cube edges are stair-stepped at 1x. S/cube-02-stood-back-1x.png. Antialias them. M. SEEN.

## 4. For the owner

- **a. Way out:** dm-1 removed it after the owner disliked an overlay "mid screen" (12-05); DP:84, CS:231, CM:102 still demand it. Recommend `Alt Esc Step back` at the bottom, 3 s after entry and on dwell.
- **b. Labels:** CS:103 (only pane ahead or under pointer) against the brief "every pane has a label" (/home/user/wt/log/design/product-briefs.md:123). Recommend every pane; change CS:103.
- **c. Notices:** old spec (glass, under island, 4 s; construct-hud-spec.md:89) against CS:207 and `shortest: 10`. Recommend the old place and material, 4 s for confirmations.
- **d. Island in a pane:** HUD:249 dims to 0.6, against DP:130. Contrast should win.
- **e. Cube:** D4 accepted four different looks; it ships four XP faces (`construct.yaml:97`). Recommend D4; "XP 1-4" explains little.

## 5. Keep

- Still space, camera-only motion, make-way for the cube.
- Start card; quiet rest state after 6 s.
- Question card: place, keycaps, and the question before the burn.
- One accent; doors, hints and labels in one glass.

Not checked: own dark captures (my switch did not take; dark is judged from the film only), German.
