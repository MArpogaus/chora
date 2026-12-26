# Open questions (reader 12-08, owner 12-08 07:20Z)
Read: answers.md, owner prompts and AskUserQuestion answers in the PM transcript, decisions-now, vision-card, rules, state, rc.md, demo-spec r2, playbook, product-briefs, findings/demo.md, demo-judge r2. UTC.

## Requirements as understood
Demo
1. One take, no cut or dissolve; keeps mc morning + screencast, tiling rice, dark mode, burn; free composition in construct between (11-17 11:47; 12-07 07:40).
2. Construct is optional; the demo builds live views side by side in it: mc flies out, voice spawns xp, cube, cylinder, panes; mouse/keys move them (12-07 07:25, 07:30, 07:40).
3. A live window crosses looks and keeps its state; central (12-07 07:40).
4. Production ready: shipped paths; real apps foot, a browser, own XP classics; seeded agenda/mail; spoken lines as captions, no audio; cloud headless take final (12-05 20:29; 12-07 07:30, 07:34).
5. Cube morphs to a curved cylinder, blurred wallpaper, fact panes slide; every pane burns to 100 % in construct, warm, ashes, caption, fade (12-05 17:02, 20:29). ANSWERED 12-08: default.
6. 2 fresh opus judges; any BLOCK/MAJOR/MINOR = FIX; owner approves a draft; rc after (12-05 20:29, 20:37; 12-07 07:41). ANSWERED 12-08: default.
Looks
7. xp: Luna replica, XP UX, own paperclip (no MS art/name), MS assets only by user import, Luna in dark mode (11-12 04:20, 04:25; 12-07 07:25; 12-05 20:32). ANSWERED 12-08: keys, pager kept with a visibility setting.
8. xp windows float only standing back, flat 1:1 in use; drag-out from inside and standing back (11-11 ~08:00; 12-07 07:17, 07:25). ANSWERED 12-08: default.
9. tiling: Hyprland motion, rice-styled bar, live plain-text config (11-11 18:40; 11-16 09:01; 12-05 20:32). ANSWERED 12-08: closes the apps.
10. mc: voice first, content shapes view; side column visible, toggled in demo (11-12 04:20; 11-16 10:05). ANSWERED 12-08: dev 720p, final 1080p.
11. construct: one hosted cube; glass HUD only in construct (11-19 10:52; 12-05 17:02). ANSWERED 12-08: yes.
Shared
12. Windows move between all looks without loss by keys, automation, voice (11-09). ANSWERED 12-08: every path.
13. Every look: start program, key list, helper, lock, power, volume, screenshot, clock; overlays in the look's costume (vision card; 12-07 07:17). ANSWERED 12-08: usable poc; daily driver next.
Quality
14. Every user-reachable path meets the demo bar; rc waits (12-07 07:41). ANSWERED 12-08: default.
15. Less code, no duplicates, style guide + guards, no haiku for code (12-07 07:54-08:25). ANSWERED 12-08: push rc.4 first.
Process
16. Week cap 27 % (12-07 07:34) + 10 % on 12-08 (07:18), computed by tokens.py (12-06 14:49); PM decides and logs on the decision page (12-07 07:32).

## Contradictions and drift
- rc scope: chose "Demo-ready state" (12-07 07:32, text: "rest is known issues") and "Same bar" (07:41). vision-card: "MINOR, COSMETIC to known issues". rc.md still has the 11-17 10:47 waiver and rc 11 = tour; state.md rc 11 = demo.
- Identity "1+2" (12-07 07:25): Showcase text "daily use comes later" vs Daily driver "demo is secondary"; 11-17 12:56: no 1.0 until daily driving.
- Cube turn in xp: 11-17 10:35 wants it "without full breakout ... switching desktops" vs 11-19 10:52 Hosted (mouse turn in construct only); judge r2 dj2-11 fails the xp pager under P5.
- Lock in xp: vision card/briefs require lock in every look vs 12-07 07:17 "Why lock button in start menu" and P5; same for Foot, Screenshot, helper-chat entries (dj1-17, dj2-10).
- Spoken yes: spec beats 2, 9 "says yes" vs C14 (11-14 17:27, injected input does not count), card "A spoken 'yes' does not count" (dj2-18); take uses the button (dm-25).
- Playbook (11-17) still says real voice, 1080p60, real hardware vs 12-05 20:29 captions and headless; take r2 is 1280x720 30 fps.
- 11-17 11:47 "Overlays explain specifics" (playbook feature captions) missing in spec r2; judge fails captions over the old look (dj2-9).
- In-xp drag: option text 12-07 07:25 "view pulls back to construct" vs spec beat 3 "nothing floats while xp is in use"; do-2 "needs a decision".
- Burn "to ashes" vs card "hidden until you restore it" (dj2-18).
- Crossing window: 12-07 07:40 example "a terminal from tiling into xp, keeping state"; the take moves a "Sunset" window (real app?) and loses it (dj2-3).
- mc column toggle (11-16 10:05) not in spec r2. Beat order changed from 11-17 11:47; spec r2 says it wins.
- Deadline drift: 11-28 (11-29 11:00), "slower after 11-30" (11-17 12:56), "today" (12-07 07:05), now 12-08.
- findings/demo.md has unresolved `<<<<<<<` markers around dj1-17, dj1-18 and do-4..6; those rows are ambiguous.

## Open questions for the owner
Ranked by effect on the demo; [default if no answer].
1. Who acts on a spoken sentence: (a) playbook calls the shipped agent tools, caption shown, or (b) a live model parses it? "No fakes" pulls to b, judging needs replay. [a] ANSWERED 12-08: default.
2. Confirming a risky act: (a) click Yes, spec text fixed, or (b) a spoken yes counts (loosens C14)? [a] ANSWERED 12-08: default.
3. In-xp drag-out: the view steps back (a) when the window crosses the screen edge, or (b) at the grab? Closes do-2. [a] ANSWERED 12-08: neither; fly out to the cube, then drag from the face.
4. Must the crossing window be a real app with visible live state (foot running a command)? Yes/no. [yes] ANSWERED 12-08: default.
5. Budget runs out with only MINOR open: (a) shorten sub-steps (Control Panel, editor, Notepad) to a clean take, (b) show it with MINOR listed, (c) ask for budget? [a, then b] ANSWERED 12-08: default.
6. Chora-only items in xp (Lock, Screenshot, Terminal, helper chat, pager): (a) strict XP: keys (Win+L, PrtSc) and XP places (Log Off dialog, tray) only, or (b) allowed if XP-styled? 5 judge MINORs. [a] ANSWERED 12-08: default.
7. Turning the cube while in xp: (a) keys only (Ctrl+Alt+arrows), no taskbar pager, or (b) only from construct? [a] ANSWERED 12-08: keys, pager kept with a visibility setting.
8. Feature captions on top of spoken-line captions (one line per beat), yes/no? [yes, after each look change ends] ANSWERED 12-08: default.
9. Burn: (a) hides panes, restorable, card says so, or (b) closes the apps? [a] ANSWERED 12-08: closes the apps.
10. Final video: (a) 1280x720 30 fps or (b) 1920x1080 30 fps? b costs render time and budget. [b if render < 2x, else a] ANSWERED 12-08: dev 720p, final 1080p.
11. Show the mc column hiding (Super+n) in beat 1, about 2 s? Yes/no. [yes if P6 holds] ANSWERED 12-08: yes.
12. rc tag: (a) only when every user path meets the demo bar, or (b) when demo paths are clean, rest known issues? Record holds both; a may take weeks. [a; vision card and rc.md rewritten] ANSWERED 12-08: every path.
13. rc claim: (a) showcase now, daily driving gates 1.0, or (b) daily driver too (multi-monitor, suspend)? Sets the "same bar" scope. [a] ANSWERED 12-08: usable poc; daily driver next.
14. Demo work ends (a) with the 12-08 day budget, or (b) up to 12-12 within day caps you set? [b, draft at end of 12-08] ANSWERED 12-08: default.
15. Tag: (a) v0.9.0-rc.5 from the demo-ready head, drop local rc.4, or (b) push rc.4 first? [a] ANSWERED 12-08: push rc.4 first.
Not asked: models, lanes, helper name, browser (12-07 07:34), M1 release Q4/5/12/13 (after the 30-day gate).

## Unmeasurable requirements
- "Smooth, natural, no glitch" (11-17 14:20, 12-05 20:37): mean grey step <= 6 per frame pair outside planned motion (320x180); no still > 2 s; motion >= 150 ms, eased; z-order and visibility asserted during every drag.
- "Burn realistic" (12-05 17:02): burnt area grows every frame to 100 % of each pane; edge hue 10-45 deg; ash visible >= 1.5 s after the last ember; both judges pass.
- "Production ready, no fakes" (12-07 07:30): each playbook step is one choractl or agent-tool call listed in docs/api.md; a guard finds no demo-only branch in plugins; every window is a packaged app.
- "xp pixel perfect" (11-12 04:20): measurement table (taskbar height, Start button, menu order and wording, title bar) from public references, one audit cell per row; judge compares with an online screenshot at the same scale.
- "Hyprland motion" (11-11 18:40): every tile open, close, resize animates 150-300 ms; no flat-colour, overlapping or stretched frame.
- mc "traditional typesetting": lines of 45-75 characters, no clipped heading (dj1-12), type scale from one table, checked by a cell.
- "Same bar on every path" (12-07 07:41): enumerated persona task list per look; each passes with no BLOCK, MAJOR or MINOR.
- "Daily driver, stable" (11-17 12:56): 30 days of owner use, chora-report logs show no crash and no lost window.
- "Clean, lean code" (11-17 04:29, 12-07 07:58): per tag, lines, duplicate blocks, clippy pedantic and debt count do not grow; no file over 1,500 lines.
- "Truly impressive" (12-05 20:37): owner approves the draft plus 2 judges at zero BLOCK, MAJOR and MINOR; nothing more is claimable.
