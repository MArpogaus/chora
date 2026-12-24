# Tiling: UX/UI review

Pictures: `S/` = `tiling/shots/`, `F/` = `tiling/f/`. Looks: `/home/user/wt/log/design/looks/`. Other paths: `/home/user/wt/fix/`. I captured both themes at 1280x720 in full, and a short set at 1920x1080 (ink) and 2560x1440@2 (paper). The helper was a fake.

## 1. Verdict
The core is intact: tiles, gaps, one glowing focus border, three bar islands, both themes. The surfaces around it have drifted: notices, helper pill and question card float over windows, and the shipped notices ignore the theme. Fix 1 to 5 before the live system.

## 2. Broken rules, worst first
1. **A notice covers the question card.** `S/question-toast-ink-1280x720.png`, also paper. Rule: `docs/design-principles.md:111`, `shared.md:32`. Fix: notices keep clear of the card, as they do for the chat. M. SEEN
2. **Notices are near-white with a foreign font in ink.** `S/toast-ink-1280x720.png`. Rule: `review-checklist.md` §8. Cause (code read): `flavors/tiling/chora-tiling-notify.service` passes no `--look`; the themed folders (48109c5c5) are wired only in `demo/services.py`, so the film hides this. Fix: pass both looks in the unit and ship the folders. S. SEEN
3. **The helper shows twice, and its pill lies on program text**, even in fullscreen; with wide gaps it straddles a border. `F/t129.0.png` (film 129.0 s), `S/fullscreen-ink-1280x720.png`. Rule: `tiling.md:42` "No dot at the bottom right", `shared.md:19`. Fix: the bar segment carries the state; remove the pill. M. SEEN
4. **A new window is see-through over its neighbour; two texts mix.** `F/ghost.png` (film 108.9 s). Rule: `docs/configuration.md:401` "opaque". Since 4ffc3093d. Fix: open opaque. S. SEEN
5. **A maximized window keeps a 2 px border, and its buttons are half under the bar.** `S/maximized-ink-1280x720.png`. Rule: `configuration.md:297`. Fix: no border; place the buttons as in fullscreen. S. SEEN
6. **The question card jumps 400 px left when the chat opens** and stands beside it. `S/question-…` against `S/chatq-ink-1280x720.png`. Rule: `shared.md:30`, `docs/hud.md:444`. Fix: draw it inside the open chat. M. SEEN
7. **The key list runs out of its panel at 720**; the last row crosses the edge. `S/keys-paper-1280x720.png`; correct at 1080. Rule: `configuration.md:334`. Fix: a third column when the rows do not fit. S. SEEN
8. **The spoken-text bubble has text of about 11 px and ends 2 px from the screen edge.** `S/speaking-ink-1280x720.png`. Rule: `shared.md:54` (14 px). S. SEEN
9. **The volume notice stays 10 s, not 1.5 s.** Measured twice, without a sound device ("Sound unavailable"). Rule: `configuration.md:305`. Cause: `shortest` in `plugins/chora-notify/src/config.rs:50`. Fix: exempt volume. S. SEEN
10. **Close (20x20) and grip (36x20) are under 24x24.** Rule: `design-principles.md:131`. Fix: invisible 24 px hit area. S. INFERRED from `closer.rs`
11. **The helper dot ignores the palette**: violet beside an orange accent, black ring on paper. `F/t129.0.png`, `F/2x.png`. Cause: fixed colours in `plugins/chora-tiling/hud/dot.svg`. Goes with 3. S. SEEN

### Cross-fade
**Right cure; I would change its timing.** da439c06f landed during this review; my captures and the film predate it, so I judge its code, not its picture (INFERRED).
- The program is already asked first (snapshot, 60 ms, request). "Resize first, then move" alone adds a wait, and a shrinking tile would show a small picture in a large box.
- The fade starts only after the fixed 640 ms, so new content is complete about 800 ms after release. In the old film it took 0.76 s, which already felt late.
- Recommend: box 200–240 ms. Growing tile: fade as soon as the program has drawn. Shrinking tile: fade so that it ends with the box.
- Watch: fade only the old picture, over an opaque new one; both unscaled, anchored top left; slow programs; Super+L held down; typing or video hidden under the old picture; `animations: false`; no frames when idle.

## 3. Polish
1. Question card: same fill as a terminal, no shadow, so it looks like program output. Add a shadow and accent edge, set the path in mono, make the key line stronger. `S/question-paper-1280x720.png`. S. SEEN
2. Launcher prompts "Apps", "Looks", "Power" have 3.1:1 contrast in ink; set the prompt colour. `S/launcher-ink-1280x720.png`. S. SEEN
3. Launcher selection is a square bar in a rounded panel; round it. S. SEEN
4. The launcher lists "Foot Server", "Foot Client", "ImageMagick (color depth=q16)"; hide them. S. SEEN
5. "No other look is running" is drawn as a selected action; make it plain text. `S/looks-ink-1280x720.png`. S. SEEN
6. Bar tooltips let tile text shine through; make them opaque. `S/clocktip-ink-1280x720.png`. S. SEEN
7. The chat's Close button takes its own row; move it into the header. `S/chat-paper-1280x720.png`. S. SEEN
8. On a live theme change the bar switches in one frame, the borders take 600 ms (film 126.9 s); use one duration. M. SEEN

## 4. For the owner to decide
- **Helper:** bar segment (`tiling.md`) or pill (`hud.yaml`)? Recommend the segment.
- **Motion:** 120–240 ms (`shared.md:68`) or 300/600 ms (`configuration.md:400`)? Recommend 200–240, and 300 for config changes.
- **Opening:** opaque (docs) or fade-in (code)? Recommend opaque.
- **Bar edge:** gradient and mono digits (`configuration.md:1838`) or the plain line and Inter that ship? Recommend the shipped one; correct the docs.
- **Layout chip:** "low on the output" (`configuration.md:360`) or centred, as built? Recommend low; it covers less.

## 5. Right, must not change
- Gradient border with glow as the only focus signal.
- Exact 12 px gaps, aligned with the bar.
- Three islands with labelled doors and the current-tag pill.
- Live config from a plain file.
- The hint for unknown keys: "Super+Q does nothing here. Super+F1 shows all keys."
