# Open questions (requirements reader, 12-08; owner order 12-08 07:20Z)

Read: answers.md in full, the owner's typed prompts and AskUserQuestion answers in the PM transcript (11-14..12-08), decisions-now, vision-card, rules, state, backlog, demo-spec r2, demo-playbook, rc.md, product-briefs, findings/demo.md, demo-judge r2. Times are UTC.

## Requirements as understood
Demo
1. One take, no cut and no dissolve, a person's morning; it keeps mc morning + screencast, tiling rice, dark mode and the burn, with free composition in construct between them (11-17 11:47; 12-07 07:40).
2. Construct is an optional view. The demo uses it to build live views side by side: mc flies out, then voice spawns xp, a cube, a cylinder and panes, and mouse and keys move them (12-07 07:25, 07:30, 07:40 "Mix").
3. At least one live window crosses looks and keeps its state. This is central (12-07 07:40).
4. Everything shown is production ready: shipped paths, real apps (foot, a browser, our XP-era classics), and seeded agenda and mail. Spoken lines appear as captions with no audio. The cloud headless take is final (12-05 20:29; 12-07 07:30, 07:34).
5. Beats 7-9: the cube morphs into a curved cylinder over a blurred wallpaper and fact panes slide over it. Then every pane burns to 100 % in construct with a warm glow, the ashes settle, a caption shows and the take fades to black (12-05 17:02, 20:29).
6. Acceptance: two fresh opus judges check the take against the spec. Any BLOCK, MAJOR or MINOR finding means FIX. The owner approves a draft video. The rc comes after the demo (12-05 20:29, 20:37; 12-07 07:41).
Looks
7. xp: a Luna replica with XP-era UX, an own paperclip helper (no MS art or name), Microsoft assets only through the user-run import. xp stays Luna in dark mode (11-12 04:20, 04:25; 12-07 07:25; 12-05 20:32).
8. xp windows float as staggered planes only when standing back and lie flat at 1:1 in use. A window can be dragged out from inside xp and from standing back (11-11 ~08:00; 12-07 07:17, 07:25).
9. tiling: Hyprland-class motion, a bar in the rice style, and a plain-text config that reloads live (11-11 18:40; 11-16 09:01; 12-05 20:32).
10. mc: voice first, content shapes the view, traditional typesetting. The side column is visible by default and is toggled in the demo (11-12 04:20; 11-16 10:05).
11. construct: one cube owned by construct (hosted). The glass HUD shows only in construct (11-19 10:52; 12-05 17:02).
Shared
12. Windows move between all four looks without loss, by keys, automation or voice (11-09).
13. Every look offers a way to start a program, the key list, the helper, lock, power, volume, screenshot and clock. Every overlay wears the costume of its look (vision card 11-12; 12-07 07:17).
Quality bar
14. Every user-reachable path meets the demo bar, and the rc waits for it (12-07 07:41 "Same bar").
15. Less code, no duplicates, a style guide with guards, no haiku for code work (12-07 07:54, 07:58, 08:21, 08:25).
Process and budget
16. Week cap of 27 % (12-07 07:34), plus 10 % for 12-08 (12-08 07:18). tokens.py computes it, no guessing (12-06 14:49). The PM decides and logs each decision on the decision page (12-07 07:32).

## Contradictions and drift
- **rc scope.** On 12-07 the owner chose "Demo-ready state" (07:32), whose option text says "the rest is known issues", and later "Same bar" (07:41). The vision card still says "MINOR and COSMETIC go to the known issues". rc.md still opens with the 11-17 10:47 "quick and dirty" waiver and defines rc 11 as the tour. state.md defines rc 11 as the demo.
- **Identity "1+2" (12-07 07:25).** The Showcase option says "daily use comes later". The Daily driver option says "Demo is secondary". On 11-17 12:56 the owner said there is no 1.0 until daily driving proves stability.
- **Cube turn in xp.** On 11-17 10:35 the owner wanted to turn the cube from xp "without full breakout ... switching desktops, turning with mouse". The 11-19 10:52 decision (Hosted) gives the mouse turn to construct alone. Judge r2 (dj2-11) flags the xp pager "1 2 3 4" as non-XP under P5.
- **Lock in xp.** The vision card and briefs require lock to be reachable in every look. On 12-07 07:17 the owner asked "Why lock button in start menu", and spec P5 forbids items XP never had. The same tension applies to the Terminal/Foot, Screenshot and "Chat with a helper" Start entries (dj1-17, dj2-10).
- **Spoken yes.** Spec beats 2 and 9 say "the person says yes". The security decision of 11-14 17:27 (C14: injected input does not count) and the card text "A spoken 'yes' does not count" (dj2-18) say otherwise, and the take answers by button (dm-25).
- **Voice and format.** The playbook of 11-17 still asks for "real voice", 1080p60 and real hardware. The owner answers of 12-05 20:29 allow captions and the cloud headless take. The r2 take is 1280x720 at 30 fps, and the playbook table was never pruned.
- **Overlays.** On 11-17 11:47 the owner asked for "Overlays explain specifics", and the playbook has a feature caption per beat. Spec r2 has only spoken-line captions, and judge r2 fails captions shown over the old look (dj2-9).
- **Drag-out from inside xp.** The option text for the in-xp drag (12-07 07:25) says "the view pulls back to construct". Spec beat 3 says "nothing floats while xp is in use". The pull cell asserts 1:1 in use. fix3-construct reports do-2 as "needs a decision".
- **Burn.** The owner asked for "burning everything down to ashes". The card says panes are "hidden until you restore it" (dj2-18).
- **Crossing window.** The 12-07 07:40 example is "a terminal dragged from tiling into xp, keeping its state". The take moves a "Sunset" window from xp to the space, into tiling and back to xp. It is not clear that this is a real app (P2), and it vanishes on the way (dj2-3).
- **Unmapped prompts.** The mc column toggle (11-16 10:05) is not in spec r2. The beat order changed: 11-17 11:47 had tiling before the xp cube, and spec r2 puts xp and the cube first (stated, spec wins).
- **Deadlines drifted.** The session end moved from 11-28 (11-29 11:00) to "slower after 11-30" (11-17 12:56), then to "today" (12-07 07:05), and now 12-08 with +10 %.
- **Unresolved merge conflict in findings/demo.md.** The `<<<<<<<` markers sit around dj1-17, dj1-18 and do-4..do-6. The state of these rows is ambiguous until the PM resolves them.

## Open questions for the owner
Ranked by effect on the demo. Each question gives the PM default in brackets, which the PM takes if there is no answer.
1. **Who acts on a spoken sentence in the take?** Options: (a) the playbook calls the shipped agent tools and shows the sentence as a caption, or (b) a real model reads each sentence live. Why it matters: "no scripted fakes" pulls toward (b), but the judges need a take that replays the same way. [a]
2. **How does the person confirm a risky act (screencast, burn)?** Options: (a) a click on Yes, with the spec text changed, or (b) a spoken yes counts, which loosens C14. Why it matters: either the spec or a security rule has to change. [a]
3. **In the in-xp drag-out, when does the view step back to construct?** Options: (a) when the window crosses the screen edge, or (b) at the grab. Why it matters: this closes do-2 and the pull cell. [a]
4. **Must the window that crosses looks be a real app with visible live state, such as foot running a command?** Yes or no. Why it matters: this is the central proof, and today a demo window does the job. [yes]
5. **The budget ends with only MINOR findings open. What happens?** Options: (a) the PM shortens sub-steps (Control Panel, editor, Notepad) until the take is clean, (b) the PM shows the take with the MINOR findings listed, or (c) the PM asks for more budget. Why it matters: "zero MINOR" and the cap collide. [a, then b]
6. **May xp show chora-only items (Lock, Screenshot, Terminal, helper chat, pager)?** Options: (a) strict XP: none of them in the xp chrome, reached instead by keys (Win+L, PrtSc) and XP places (the Log Off dialog, the tray), or (b) allowed when styled as XP. Why it matters: the shared bar and P5 conflict, and judge r2 has 5 MINOR findings here. [a]
7. **Where can the cube be turned while in xp?** Options: (a) by keys only (Ctrl+Alt+arrows), with no pager in the taskbar, or (b) only from construct (hosted). Why it matters: the 11-17 wish and the 11-19 decision conflict. [a]
8. **Should feature captions (one short line per beat, for example "windows keep state across looks") appear on top of the spoken-line captions?** Yes or no. Why it matters: this was asked for on 11-17 but is missing from spec r2, and a judge fails captions shown at the wrong moment. [yes, shown only after the look change finishes]
9. **What does the burn do to the apps?** Options: (a) it hides the panes, which can be restored, and the card says so, or (b) it closes the apps. Why it matters: production ready and P7 honesty. [a]
10. **What is the format of the final video?** Options: (a) 1280x720 at 30 fps, as now, or (b) 1920x1080 at 30 fps. Why it matters: (b) raises render time and budget, but reads better on Reddit. [b if render time stays under 2x, else a]
11. **Should the take show the mc side column hiding with Super+n (11-16 10:05)?** Yes or no. Why it matters: it adds about 2 s to beat 1. [yes, if beat 1 keeps P6]
12. **When does the rc tag happen?** Options: (a) only when every user path meets the demo bar (12-07 07:41), or (b) when the demo paths are clean, with the rest as known issues. Why it matters: (a) may take weeks, and the record holds both. [a; the vision card and rc.md would be rewritten to match]
13. **What does chora claim at the rc?** Options: (a) a showcase now, with daily driving gating 1.0, or (b) a daily driver now as well (multi-monitor, suspend). Why it matters: the scope of the "same bar" and the README claim. [a]
14. **Where does the demo work end?** Options: (a) when the 12-08 day budget runs out, whatever the state, or (b) it goes on until 12-12 within the day caps you set. Why it matters: plan length. [b, with a draft at the end of 12-08]
15. **Which tag does the rc get?** Options: (a) v0.9.0-rc.5 from the demo-ready head, with the local rc.4 dropped, or (b) push rc.4 first. Why it matters: release notes and CI. [a]

Not asked, because the PM owns them or they are already decided: models and lanes, the helper's name, the browser choice (12-07 07:34), and the M1 release questions Q4/Q5/Q12/Q13 (after the 30-day gate).

## Unmeasurable requirements
- **"Smooth, natural, no glitch" (11-17 14:20, 12-05 20:37).** Proposed check: in every frame pair outside planned motion, the mean grey step is at most 6 (320x180). No still stretch is longer than 2 s. Every planned motion is at least 150 ms long and eased. A z-order or visibility assert runs during every drag.
- **"Burn realistic" (12-05 17:02).** Proposed check: the burnt area grows every frame up to 100 % of each pane. The edge pixels have hue 10-45 degrees. Ash particles stay visible for at least 1.5 s after the last ember. Both judges pass the burn.
- **"Production ready, no scripted fakes" (12-07 07:30).** Proposed check: each playbook step is one choractl or agent-tool call that is listed in docs/api.md. There is no demo-only branch in plugins (a guard greps for demo flags). Every window in the take belongs to a packaged app.
- **"xp pixel perfect" (11-12 04:20).** Proposed check: a measurement table of taskbar height, Start button, menu order and wording, and title-bar metrics, taken from public references. Audit cells check each row. The judge compares with an online screenshot at the same scale.
- **"Hyprland-class motion" (11-11 18:40).** Proposed check: every tile open, close and resize animates over 150-300 ms. No frame shows a flat-colour tile, an overlap or stretched content.
- **"Content shapes the view, traditional typesetting" (mc).** Proposed check: lines of 45-75 characters, no clipped heading (dj1-12), and a type scale from one table checked by a cell.
- **"Same bar on every user-reachable path" (12-07 07:41).** Proposed check: an enumerated path list (persona task list per look). Each path passes the persona check with no BLOCK, MAJOR or MINOR finding.
- **"Daily driver, stability" (11-17 12:56).** Proposed check: 30 days of owner use, where each session log shows no crash and no lost window. chora-report logs the hours.
- **"Clean, lean code" (11-17 04:29, 12-07 07:58).** Proposed check: the per-tag total of lines, duplicate blocks (a tool count), clippy pedantic warnings and the debt count does not grow, and no file is over 1,500 lines.
- **"Truly impressive, perfection" (12-05 20:37).** Proposed check: the owner approves the draft, and both judges report zero BLOCK, MAJOR and MINOR findings. There is no other measure, so do not claim more than that.
