# mc: UX/UI review (2026-12-24)

Pictures: `mc/shots/NAME-THEME-SIZE-s1.png`; light 1280x720 unless said. Film: /tmp/rec70/playbook.mp4. S = docs/mc-style.md, P = docs/design-principles.md, B = design/product-briefs.md, V = design/looks/mc-v2.md. All SEEN unless marked.

## 1. Verdict
The page is intact: one left edge, hairlines, few sizes, a calm margin. The margin concept is not: notices, questions and spoken answers float over the page or the doors. The Terminal page fails on its first visit.

## 2. Broken rules, worst first
1. **Terminal page stays faded on first open**: opacity 0.13 to 0.25, invisible in dark; 3 of 3 sessions, unchanged after 11 s, fine on the second visit. `70-terminal` (dark), `92-terminal-later`. P:94. Cause INFERRED: `note_window` updates the scene group during its fade, which ends the animation (docs/api.md:363); since 9468f6cdd. Fix: update before the fade. S.
2. **A notice hides all five doors.** At 1920 it also cuts "→ 2 The Morning" and the last door row (card 537 px, column 448). `10-notice`, `11-notice-three` (1920x1080), film 19.6 s. B:142, S:78, S:86. Since 675ebd550 and 48109c5c5; 2f44265d1 fixed only 1280. Fix: section 6. M.
3. **An urgent notice blocks all later ones**: after 16 s the next mail still waits, uncounted. `12-notice-urgent`. P:94. Fix: show several. M.
4. **The question covers heading and text** (560 px) with the chat closed; with it open it sits correctly in the column. `20-question`, `32-chat-question`. B:93, V:78. Fix: section 6. M.
5. **Hiding the column is a dead end for the mouse**: doors, Mute and the way back go. `41-nocolumn`. P:79, P:84. Fix: "Show column" in the footer. S.
6. **A spoken answer starts at x 95, not 160,** and hides both page links. `60-say`. S:72. Row since a9ba8dd0a. Fix: x margin 156, links stay. S.
7. **Notice type is foreign**: bold Times, 16 px. S:13, S:20, S:36. Pagella is named without its fallback, and `family_of` (card.rs:156) refuses a list. Since 48109c5c5. S.
8. **Helpers page shows one of two helpers at 1280**, above 300 empty pixels. `80-helperspage`. S:103. Fix: two half columns. S.
9. **Launcher and power menu**: mono type, 2 px border, 19 px rows. `51-launcher`, `52-power`. S:13, S:68, S:78. Since cd277ee40. Fix: Inter, 1 px, 28 px in `menus.rs`. S.

## 3. Polish (all S)
1. The volume box cuts the row "Super+A" in half and is wider than the column. `90-volume`. S:86. Start it on a row edge.
2. "Start a program or run a / command" wraps: six rows take seven lines. S:119, B:100. Say "Start a program" in every look.
3. "The day": wrapped lines run back under the time. `04-morning` (1920x1080). S:72. Hang the text.
4. "2 running" counts a finished helper (agent.rs:453). `80-helperspage`. P:94.
5. Beside a program the helpers jump to the header; the column is empty. `70-terminal`. Keep them in the column.
6. Bold Inter in the chat question and on Yes/No. `31-chat`. S:36. Use 500.

## 4. For the owner to decide
- **D110 "a look draws no notice" / B:93 "in the margin"**: keep both; mc gives the place, chora-notify draws.
- **S:78 "no boxes" / boxed question (V:77) and volume (S:140)**: allow one box, the question.
- **Notice place**: docs/configuration.md:1554 and notify/README.md:8 say bottom left, the look folder right. Right wins; correct both texts.
- **V:50 "the page never reflows"** was dropped silently; hiding the column widens the text. Keep it, document it.
- **V:57 "Nothing new."** went with 675ebd550. Leave it out.
- **Four sizes (B:98) / five (S:20)**: five.

## 5. Must not change
- Grid 28, left edge 160, column 888 to 1224, hairline 860.
- One accent; dark equals light.
- The question inside the open chat.
- The focus bar; doors stay while the chat is open.

## 6. Notices and questions in the margin
**Mechanism.** Like `mc.chat.slot`: mc emits `mc.notice.slot {output, rect}`; chora-notify, still the only server, draws rows there, no card.

**Look.** Between chat and keys, so no door moves. Head in `label`, `Clear` flush right. Title in `body`, time flush right and text below in `margin`, two lines at most. No box, bold or close button; only "Urgent" is `red`.

**Several.** Urgent first, then newest; three, then "+2 more". Without room the key list folds to its first row. A normal notice leaves after its time but stays counted (`Show`); an urgent one stays until a click.

**Click.** Focus bar; a click runs the action and dismisses.

**Chat open or question waiting.** One line under the chat head, `3 notices  Show`; the field stays put.

**Program on the page.** Same place, beside it.

**Column hidden.** One line in the empty row above the footer (y 644); the column stays hidden. It waits while an answer is spoken.

**Question.** Always the card of `32-chat-question`, in place of chat and keys, never taking the keyboard. A hidden column returns until the answer.

```
y = top of row, 1280x720
      x 888                          x 1224
 28   Mute                      Listening ●
 84   HELPERS
112   ● Atlas     working · Write file
140   ✓ Coder     done · Fix the build
196   CHAT                          Working
224   Chat with a helper ...        Super+A
280   NOTICES 2                       Clear
308   Urgent: Backup failed           12:04
336   The disk /srv/backup is full.
364   Mail from Ben                   12:06
392   Lunch on Friday?
574   ───────────────────────────── (faint)
588   Super+F1    All keys
644   Programs    Lock        Power
672   Screenshot  Volume 40%
```

**Limits.** Headless; no 2x; dark only at 1280. Pagella is missing here, so small caps were not judged. Volume level is a stub.
