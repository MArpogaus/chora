# Review of chora as a whole

Folders: R = review, W = R/whole, D = /home/user/wt/fix/docs, L = /home/user/wt/log/design. SEEN = picture looked at or time measured, INFERRED = code or text only.

## 1. Verdict
The concept is intact in chat, helper, focus mark and the change of costume when one enters a view. It is broken where one shared program replaced four own forms: notices, the question card of mc, launcher and power menu. The film hides part of this, because only the demo gives the notices the style of each view.

## 2. Broken rules, worst first
1. **xp dark: the file path in the question cannot be read**, near-white on beige, so a person allows a write without seeing where. W/f/xdq.png, W/cap/xp-dark-question.png. D/design-principles.md:94, :127. `plugins/chora-assistant/src/card.rs:466` fixes the fill `#ECE9D8`; since 728d98b0a (12-04), which made the balloon dark. Fix: take the strip colour from the `dark:` block. S. SEEN
2. **Installed notices do not wear the view.** Construct and tiling show a neutral white card; in an xp face it covers the paperclip. W/cap/construct-light-notice.png, R/tiling/shots/volume-ink-1280x720.png, R/construct/shots/cube-07-notice-in-face-1x.png. L/product-briefs.md:143, D/construct-style.md:179. Only `demo/services.py:196` passes `--look`; the service files do not, and the Arch package leaves out `plugins/chora-notify/looks/`. Since f4e03e757 and 926bb214 (11-19). Fix: install the folders and make them the default. S. SEEN (package: INFERRED)
3. **mc notices left the column.** The documented command gives a dark box on the light page (W/cap/mc-light-notice.png); the film gives a box over the doors, with a bold title in a third typeface (R/mc/shots/11-notice-three-light-1280x720-s1.png). L/looks/mc-v2.md:7, :16; D/mc-style.md:13, :36, :78. Since 675ebd550. Fix: section 6. M. SEEN
4. **mc question covers the page.** With the chat closed, a 560 px card crosses the hairline and hides text. W/f/t13.5.png, W/cap/mc-light-question.png. L/looks/mc-v2.md:16. Since d86ee4ca9 (11-19). Fix: a question opens the column's chat section, where the card already looks right (R/mc/shots/32-chat-question-light-1280x720-s1.png). M. SEEN
5. **Launcher and power menu are foreign in construct**: beige box, monospace, over the start card. W/cap/construct-light-launcher.png, -power.png. D/construct-style.md:179, :205. In mc the colours fit, but not typeface and box (W/cap/mc-light-launcher.png). Fix: a fuzzel theme per view, as tiling has. S. SEEN
6. **Super+F1 inside an xp face shows construct's list**, walk keys included, none of xp's own, under "Only the keys that work now are listed"; the paperclip covers "Close". R/construct/shots/cube-05-keys-in-face-1x.png. D/construct-style.md:227. Fix: list the keys of the face plus "Step back". M. SEEN
7. **The volume notice stays 10.2 s** (measured in tiling); D/configuration.md:305 and :2467 promise 1.5 s. The minimum time of `chora-notify` overrides it. Fix: honour a shorter time that the sender names. S. SEEN
8. **A click on the volume differs**: slider in mc and xp, mute in construct (SEEN) and tiling (INFERRED). D/design-principles.md:65. xp since 81a29fe8e. Fix: slider everywhere, mute inside it. M.
9. **Questions show internal words**: "cube open of the plugin construct: back true, faces 4". Film 27 s. D/design-principles.md:94. Fix: one plain sentence per method. M. SEEN

## 3. Polish
1. xp dark: yellow notice beside dark helper balloon. W/cap/xp-dark-notice.png. S. SEEN
2. Two balloons at once in xp; the brief says none beside the helper's (L/product-briefs.md:53). W/cap/xp-light-question-notice.png. Fix: hold notices while the balloon is open. S. SEEN
3. tiling question: a leftover bubble shows behind the card. R/tiling/shots/question-paper-1280x720.png. S. SEEN
4. mc spoken line starts at x 95, text at 160 (D/mc-style.md:72). W/cap/mc-light-say.png. S. SEEN
5. One act, three wordings: "Give window to Tiling", "Give window to a look", "Move window to another look" (D114). S. SEEN
6. tiling key list: last row runs over the panel edge. R/tiling/shots/keys-paper-1280x720.png. S. SEEN

## 4. Matrix (✗ = breaks character or differs without reason)

| Thing | mc | construct | xp | tiling |
|---|---|---|---|---|
| Notice | box ✗ | white card ✗ | yellow balloon | white card ✗ |
| Question | card over page ✗ | glass under capsule | group box in balloon | plain card |
| Chat (Super+A, Esc) | in column | glass column | balloon | panel, re-tiles |
| Chat hint | "Write to Atlas" ✗ | "Type a message, then Enter." | same | same |
| Voice state | word and dot | capsule, word | paperclip, no word (known sh-14) | word and dot |
| Keys (Super+F1) | column | glass, search | Help window | overlay |
| Launcher (Super+Space) | box, monospace ✗ | raw beige ✗ | "Open:" box | themed "Apps" |
| Volume click | slider | mutes ✗ | slider menu | mutes ✗ |
| Power (Super+Shift+E) | list, monospace ✗ | raw beige ✗ | Turn off computer | themed list |
| Close window | none | Super+X | red button, Alt+F4 | ×, Super+Shift+C |
| Super+Shift+C | – | adds a cylinder ✗ | – | closes the window |
| Super+drag | moves | moves | turns the cube ✗ | moves |
| Dark | yes | yes | balloon only | yes |

Alt+Y and Alt+N, the state words and "Screenshot saved" are the same everywhere. Focus marks differ by design (bar, glow, title colour, gradient). Lock and screenshot: doors in mc and construct, menus in xp and tiling.

## 5. Views inside views
- **Stood back**: construct's capsule, question and notice show. The hosted mc drops its state word but keeps a lone "Mute" (W/cap/host-tiling-back.png); remove it. SEEN
- **Inside mc or an xp face**: the hosted view's state, question and, with `--look`, notice show; construct's capsule goes. Right by L/looks/combinations.md:26-31. W/cap/host-mc-question.png, host-xp-question.png. SEEN
- **Inside tiling**: its state dot shows (film 102-130 s). SEEN. Question and notice there: not captured.
- **Wrong**: installed notice (2.2) and key list (2.6).
- Cylinder card: seen only stood back; right.

## 6. Lost on the way

| Lost | By |
|---|---|
| mc: notices as text in the column, with time, newest first, red for urgent | 675ebd550, D110 |
| mc: question in the column | d86ee4ca9 |
| construct: one-line glass notice | 926bb214, D110 |
| construct: moving bars of the voice display; the style guide still names them | 6a5cfc1d8 |
| tiling: notices in theme colours, moving aside for the chat | f4e03e757 |
| xp: "no other balloon" | D110 (INFERRED) |

Common cause: D110 ("A look draws no notice of its own") joined service and drawing. The helper has the better pattern: `chora-assistant` owns the behaviour, mc gives it a `slot` in its page.

**Recommendation:** amend D110. `chora-notify` stays the only server and keeps queue, time and history; a view may offer a slot, and mc does. Then the column shows notices as plain lines.

## 7. Settings
Truly shared: `bindings`, `dark` (system file), and a test switch (`crates/chora-kit/src/settings.rs:42`).

Not shared, though D93 promises it: effects (list in tiling and construct, switches in xp, none in mc), style, programs (terminal and launcher only in xp and construct), clock format (four ways).

Doors: xp has dialogs, tiling opens the file with Super+S, mc and construct have none.

**Recommendation:** one content model, drawn by each view; not one dialog program, which would repeat the mistake of D110. The key list (D114) already works this way. `chora-kit` holds a short, hand-picked list of sheets: Display, Sound, Date and time, Programs, Keys, Notices, Effects. Each row names a setting, its words, kind and limits; ranges come from the schema of D62. xp draws property sheets, mc a page, construct glass, tiling an overlay. All save through `settings.set`. First finish D93 for effects, programs and clock.

Amend: D62 (its last sentence excludes a generic form), D93 (reduce to what is really shared), and the tiling brief (L/product-briefs.md:79, "Not goals: a settings GUI"). D63 stays: xp keeps its exact dialogs. D73 stays: no theme system.

Unsure: which view's file changes when several run; how to guard settings that hold commands; whether tiling users want it.

## 8. Contradictions for the owner
1. D110 against the mc brief (notices in the margin). Recommend the slot.
2. Super+drag "moves a window" (D/design-principles.md:69) against xp's cube turn (D/configuration.md:2550, since cce05d970). Recommend move everywhere; Ctrl+Alt+arrows still turn.
3. Super+Shift+C closes in tiling, adds a cylinder in construct. Recommend a new key for the cylinder.
4. xp dark: "Luna, unchanged" with a dark helper balloon (D/configuration.md:74) against yellow `#FFFFE1` (D/xp-style.md:32). Recommend yellow always; this also cures 2.1.

## 9. Right, must not change
- The helper changes costume on entering a view.
- mc chat in the column; construct's glass question and key list.
- tiling's launcher and power menu: the model for 2.5.
- xp Help and Support as key list.
- Same main keys, and one own focus mark per view.

Not checked: real helper, two screens, German, scale 2, muted state.
