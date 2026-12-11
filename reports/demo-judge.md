# demo-judge

## r1

Judge: opus, fresh eyes (reports/demo-polish.md "## r2 judge" read only after my own pass). Take: media/demo-merge-r5/playbook.mp4 (176.6 s, 5299 frames, 1280x720 at 30 fps; full take of 932e1052d, 9 PASS, no RED line). Base of the lane: 932e1052d. Step 0: `git fetch --unshallow`, `cargo check --workspace` and `cargo build --workspace` green. Frames: media/demo-judge-r1/ (fNNNN = frame number at 30 fps, t = f/30).

**Verdict: FIX.** BLOCK 0, MAJOR 4, MINOR 12, COSMETIC 4 (dj1-1 to dj1-20). All four MAJOR rows are seen a second time in a retake of beats 1, 3 and 4 (see "Retake").

How I read it: 4 fps over the whole take (12 overview sheets at 1 fps, 15 sheets at 4 fps), the frame-to-frame mean difference of all 5299 frames (160x90 grey) for pops and static stretches, then 30 fps strips and full-size crops at every cut, drag, tile-in, morph, fade, burn and caption (0-2.2, 13-19.5, 19.5, 21.2, 27.5, 31.0, 34.9-38.4, 41.4, 47-48.5, 51.0, 54.3-55.3, 58.2, 74.0-74.7, 77.2-78.6, 79.8, 85.7, 86.7, 89.8, 102.0, 114.1, 117.3, 120.1, 123.2, 126.3, 129.0, 131-133, 139.5-141.2, 148.3, 151.5-152.9, 159.4, 160.5-167.5, 167.6-176.6), and pixel-level motion boxes (full size, threshold 20) inside every stretch that looked static.

Fix groups (each one sonnet lane):
- **A. chora-construct, pull-out and fly-out of beat 3** (MAJOR): dj1-2, dj1-3 (reopen dm-2, dm-9, dm-21).
- **B. chora-tiling, windows that come and go and the reload** (MAJOR): dj1-4, dj1-5, dj1-7 (reopen dm-23, the MINOR part of dm-24).
- **C. demo/ playbook and seeded morning (beats 1, 2, 4, 9)**: dj1-1 (MAJOR), dj1-6, dj1-9, dj1-10, dj1-15, dj1-19.
- **D. take clock in chora-xp tray and chora-tiling bar**: dj1-8.
- **E. shell HUD and voice surface (question card, toasts, dark pills)**: dj1-11 (dm-27), dj1-13, dj1-14, dj1-18.
- **F. chora-mc page layout**: dj1-12.
- **G. construct scene beats 8-9 (blur, ring turn)**: dj1-16, dj1-20; plus dj1-17 (chora-xp Start menu, COSMETIC) for any xp lane.

### Findings per beat

| id | beat | time (s, frame) | severity | element | one line | frame file |
|---|---|---|---|---|---|---|
| dj1-1 | 1 | 0.00-1.17 (f0-f35), 1.20 (f36) | MAJOR | mc page, first frame | The take opens on the end state of beat 1: lead "Record a chora screencast", "2 entries today, none left.", "Also due: Water the plants." (false at 07:42 with a standup at 09:30). At f36 lead and body vanish in one frame, then "Good morning" and "3 entries today, the next at 09:30" fade in. A false first picture and a one-frame snap. Second sighting: see Retake. | b1-stale-open-f35-f36.jpg |
| dj1-9 | 1 | 14.33-19.43 (f430-f583) | MINOR | dead time | After the page reacts to "Record a chora screencast." nothing changes for 5.1 s but a pointer creeping about 100 px (every changed box is the pointer, 80-140 px); the take's static check counts the pointer as motion. | b1-static-14-19s.jpg |
| dj1-12 | 1, 6 | 16.0 (f480), 124.0 (f3720) | MINOR | mc page "Overnight" | The "Overnight" heading is cut in half by the Mail block above it, on the light page and on the dark page. | b1-overnight-clipped-16s-124s.jpg |
| dj1-15 | 1->2 | 19.47-19.87 | MINOR | story | The playbook starts the screencast "from the task card" in mc; the card's "Start" stands on the page (16 s), is never used, and the take dissolves to xp for no visible reason, where Coder asks. The beat's story needs the caption. | dm6-dissolve-f585-f590.jpg |
| dj1-13 | 2 | 21.2-27.5 (f636-f826) | MINOR | question card text | "Coder wants to run Record the screen (screencast.start of mc). Allow?" and the box "Record the screen (screencast.start of mc)": an internal method name, twice, in the one card a viewer must read. | b2-card-pops-f635-f636.jpg |
| dj1-14 | 2, 9 | 21.20 (f636), 27.53 (f826), 31.03 (f931), 159.40 (f4782) | MINOR | card and toast | The question card appears and vanishes in one frame (beat 2 and beat 9), the "Screencast saved" toast vanishes in one frame; the rest of the take fades. | b2-card-pops-f635-f636.jpg, dm25-b9-card-closes-f4781-f4782.jpg |
| dj1-8 | 2-6 | 24.0 (xp tray), 62.0 (tiling bar) | MINOR | clocks | xp tray reads 4:07 PM to 4:22 PM and the tiling bar "Sun 06 Dec 16:11" to "16:21", while mc, construct and the saved file say Sunday 6 December 07:42 (the wall clock of the recording leaks into xp and tiling). The tiling bar also says "No sound" where mc and construct say "Volume 40%". | b3-pullout-jumps-f1089-f1090-f1092-f1093.jpg (tray "4:09 PM"), b4-reload-jump-f2223-f2224.jpg (bar "16:14") |
| dj1-2 | 3 | 36.33 (f1090), 36.43 (f1093), 38.30 (f1149) | MAJOR | pull-out | The dragged sunset window jumps three times, one frame each: framed xp window -> larger tilted pane without frame, moved up-left, with a blue patch left at its old place (f1090); larger again (f1093); larger again and the chora window behind turns into an empty dark box (f1149). The pull is three teleports. Second sighting: three places in the take. | b3-pullout-jumps-f1089-f1090-f1092-f1093.jpg, b3-pullout-jump-f1148-f1149.jpg |
| dj1-3 | 3 | 41.40 (f1241->f1242) | MAJOR | fly out | First frame of the fly out: the xp screen drops to about 81 % while the pulled pane snaps from about 52 % to 18 % of the screen width and away from the face; the 2D->3D swap the dm-2 note names. Second sighting: see Retake. (The step-outs at 86.70, 114.10 and 128.97 start with one 10 % step of an ease-out and read as motion; not a finding.) | b3-flyout-snap-f1241-f1242.jpg |
| dj1-5 | 4 | 51.03 (f1531), 54.43 (f1633) | MINOR | tile-in | A new window shows at about 95 % of its tile in one frame (chora at 51.03, the editor at 54.43, which covers chora; chora comes back 7 frames later sliding out from behind it). Neighbours slide, the new window does not tile in. | b4-tilein-pop-f1530-f1531.jpg, b4-editor-pop-f1632-f1633.jpg |
| dj1-6 | 4 | 54.4-58.17, 58.20 (f1746) | MINOR | editor | The third window first shows an unrelated Rust file (wobbly.rs, NORMAL, about 6 px type) for 3.8 s, then snaps in one frame to chora-tiling.yaml in large type; nothing on screen opens the config (dm-24 remainder). | b4-wobbly-to-yaml-f1745-f1746.jpg |
| dj1-7 | 4 | 74.13 (f2223->f2224) | MINOR | config reload | On save the content of all three tiles jumps in one frame (the editor re-scrolls, the chora page re-lays out at a smaller scale, the sunset shifts); only the borders then fade over 0.4 s (dm-24 MINOR remainder). | b4-reload-jump-f2223-f2224.jpg |
| dj1-4 | 4 | 77.30 (f2319) to 79.8; 54.33 (f1630) | MAJOR | tiling, window leaves | On "back to construct" the sunset tile vanishes in one frame, the chora tile shows its old small buffer, then grows to the whole right column with its lower half an empty grey box for about 2.5 s until the dissolve: see-through and stale content (dm-23 class). Second sighting: 54.33 the chora content jumps in scale in one frame (stale buffer), and the Retake. | b4-grey-tile-f2318-f2319-f2380.jpg |
| dj1-17 | 5 | 95-101 | COSMETIC | xp Start menu | "Foot" and "Foot Client" stand under "Terminal": raw app names in the pixel-perfect menu. | dm1-xp-no-cube-hud-100s.jpg |
| dj1-11 | 6 | 117.33 (f3520) | MINOR | HUD pills (dm-27) | The top bar, hint bar and LISTENING pill drop about 60 grey levels in one frame, then the space fades from light to dark over 0.9 s (117.33-118.2, smooth). The pills still snap. | b6-pills-snap-f3519-f3520.jpg |
| dj1-16 | 8 | 148.30 (f4449) | MINOR | blurred background | A sunset-coloured blurred block pops into the background behind the cylinder in one frame and stays. | b8-bg-blob-f4448-f4449.jpg |
| dj1-20 | 8->9 | 151.47-152.1, step at 151.57 (f4547) | COSMETIC | ring turn | The cylinder whips about three faces back in 0.6 s while it morphs to the cube; one-frame step at f4547. The last fact ("Looks are plugins") is on screen 3 s. | - |
| dj1-18 | 9 | 154-159.4 | COSMETIC | agent name | "Question from Atlas" in beat 9, "Question from Coder" in beat 2; the mc page lists only "coder". Atlas is never introduced. | dm25-b9-card-closes-f4781-f4782.jpg |
| dj1-10 | 9 | 167.57-171.73 (f5027-f5152) | MINOR | ashes and dead time | The burn ends and the stage is empty for 4.2 s: no ash is visible (4x brightened frame shows only the floor), only the top bar and the pointer; then the closing line. "Ashes settle" is not shown. | b9-empty-stage-169.5s.jpg |
| dj1-19 | 9 | 171.7-176.6 | COSMETIC | closing | The construct top bar and the pointer stay over the closing line and the fade to black. | dm17-close-172s-176s.jpg |

Per beat, what holds (no finding): beat 1 date "SUNDAY 6 DECEMBER 07:42", weather, helper, mail and agenda filled, voice lines as captions; beat 2 dissolve mc->xp 13 frames (19.47-19.87), toast "~/Videos/Screencasts/2026-12-06_07-42-00.mp4"; beat 3 xp frame and cube HUD only in construct; beat 4 dissolves in and out (47.5-48.5, 79.8-80.6), three tiles with gaps, readable edit "/gap_", gap_outer 12->32, gap_inner 12->24, palette accent typed, `"chora-tiling.yaml" 200L written`; beat 5 Start menu, Control Panel cascade, Notepad "A morning with chora", volume tip on the tray, no construct HUD on xp; beat 6 construct, tiling and mc dark, xp keeps Luna; beat 7 morph cube->curved cylinder over 1.3 s with the blurred wallpaper fading in; beat 8 three facts, body type readable; beat 9 card answered, burn with an orange edge glow from 161.7 to 167.5 over all faces, closing line, last frame black (mean 0.08).

### dm rows on this take

| row | state before | on this take | frame |
|---|---|---|---|
| dm-1 | closed | closed: xp (86-113 s) shows no cube overlay, face strip or key hints. | dm1-xp-no-cube-hud-100s.jpg |
| dm-2 | fix landed, not judged | **reopened** as dj1-2 and dj1-3. | b3-flyout-snap-f1241-f1242.jpg |
| dm-3 | closed | closed: burn in construct, every face, warm edge glow (161.7-167.5); the ash part is dj1-10. | dm18-dm26-burn-162-164-166-167s.jpg |
| dm-4 | open | open: this report lists the glitches (dj1-1..20). | - |
| dm-5 | partly | closed as MAJOR (beat 1 now has voice lines, reactions and pointer); the 5.1 s tail is dj1-9 (MINOR). | b1-static-14-19s.jpg |
| dm-6 | fix landed, not judged | closed: 13-frame dissolve 19.47-19.87. | dm6-dissolve-f585-f590.jpg |
| dm-7 | closed, not judged | closed: no temp path. | dm20-toast-f870-f915.jpg |
| dm-8 | partly | closed: after yes (27.5) the toasts, caption and drag follow within 7 s; longest still stretch 3.2 s (21.8-25.0, waiting on the card). | - |
| dm-9 | fix landed, not judged | **reopened** as dj1-2. | b3-pullout-jumps-f1089-f1090-f1092-f1093.jpg |
| dm-10 | fix landed, not judged | closed: three tiles with gaps, 55-79 s. | dm10-three-tiles-62s-73s.jpg |
| dm-11 | fix landed, not judged | closed: no cube flash before "back to construct"; that moment now has dj1-4. | b4-grey-tile-f2318-f2319-f2380.jpg |
| dm-12 | fix landed, not judged | closed: construct fades over 0.9 s, tiling and mc dark, xp Luna (118, 121, 124, 127 s); the pills are dj1-11. | dm12-dark-looks-118-121-124-127s.jpg |
| dm-13 | fix landed, gate red | closed on the take: continuous morph 131.7-133.0. | dm13-morph-f3950-f3970-f3990-f4050.jpg |
| dm-14 | closed (edge) | closed: curved band, blurred wallpaper. | dm13-morph-f3950-f3970-f3990-f4050.jpg |
| dm-15 | not closed | closed: no stretch over 3 s in 126-151. | - |
| dm-16 | closed (text) | closed: three facts turn in slowly, body type readable. | dm16-facts-145s.jpg |
| dm-17 | not judged | closed: closing line 171.7, fade to black to 176.6. | dm17-close-172s-176s.jpg |
| dm-18 | closed, not judged | closed: no vanish at 60 %; the burn runs to the last strip and fades at 167.0-167.5. | dm18-dm26-burn-162-164-166-167s.jpg |
| dm-19 | fixed, static not run | closed as MAJOR (clock 07:42, weather, helper, reactions); 5.1 s tail is dj1-9. | b1-static-14-19s.jpg |
| dm-20 | closed | closed: "~/Videos/Screencasts/2026-12-06_07-42-00.mp4". | dm20-toast-f870-f915.jpg |
| dm-21 | closed on the take | **reopened** as dj1-2 (frame lost, size and position jump in one frame, three times). | b3-pullout-jump-f1148-f1149.jpg |
| dm-22 | closed | closed: 24-frame dissolves in and out, the bar stays. | - |
| dm-23 | closed | **reopened** as dj1-4 (MAJOR) and dj1-5 (MINOR). | b4-grey-tile-f2318-f2319-f2380.jpg |
| dm-24 | closed on the take | MAJOR part closed (edit and save readable); MINOR parts open as dj1-6 and dj1-7. | b4-reload-jump-f2223-f2224.jpg |
| dm-25 | closed | closed: the card is answered by its Yes button and closes at 159.40 (in one frame: dj1-14). | dm25-b9-card-closes-f4781-f4782.jpg |
| dm-26 | closed | closed: no vanish, burn continuous. | dm18-dm26-burn-162-164-166-167s.jpg |
| dm-27 | open, half done | background part closed (0.9 s fade); pill snap open as dj1-11. | b6-pills-snap-f3519-f3520.jpg |

### Retake

`PLAYBOOK_OUT=<scratch> python3 demo/playbook.py --beats 1,3,4` on 932e1052d (recorded, not `--check`, so the frames can be read): beats 1, 3 and 4 PASS, the only red line is `pace: the take is 72 s` (a three-beat take is short by design). Log: media/demo-judge-r1/retake-beats-1-3-4.log. Frame numbers below are of the retake.
- dj1-1: same stale opening, "2 entries today, none left." until f35, gone at f36 (1.20 s). retake-dj1-1-f35-f36.jpg
- dj1-2: same pull-out jumps at f749 (frame lost, tilted, blue patch), f752 and f808 (chora behind goes blank). retake-dj1-2-f748-f749-f752-f808.jpg
- dj1-3: same first fly-out frame at f900->f901 (30.03 s, mean step 51.8 as in the take). retake-dj1-3-f900-f901.jpg
- dj1-4: same at f1974 (65.80 s, step 36.6 as in the take): sunset gone in one frame, grey lower half until the dissolve. retake-dj1-4-f1973-f1974-f2025.jpg
The beat 1 dead tail is also the same (13.47-19.43 s, only the pointer).

Compared with "## r2 judge" (read after my pass): the old rows on dead time, cuts, the temp path, the morph, the cylinder, the burn vanish and the static end are gone on this take. Still seen: the internal method name on the card (dj1-13), "Foot"/"Foot Client" (dj1-17), Atlas vs Coder (dj1-18), and the clock mismatch (dj1-8, was a sub-row there).

## r2

Judge: opus, fresh eyes (design/demo-spec.md r2 first, then design/demo-playbook.md; "## r1" read only after my own pass). Take: media/demo-fix2-c/playbook.mp4 (163.1 s, 4894 frames, 1280x720 at 30 fps; take of 5cae9f34e, playbook.log 9 PASS, red `pop` at 43.83 s). Lane base 5cae9f34e; `cargo build --workspace` green; no retake (every MAJOR below is seen twice in the stored take). Frames: media/demo-judge-r2/ (34 images).

**Verdict: FIX.** BLOCK 0, MAJOR 13, MINOR 24, COSMETIC 4. New rows dj2-1..dj2-19 (MAJOR 5, MINOR 11, COSMETIC 3); open or reopened from earlier rounds: MAJOR 8 (dj1-2, dj1-3, dj1-4, do-1..do-5), MINOR 13 (dj1-5..dj1-8, dj1-11..dj1-14, dj1-16..dj1-19, do-6), COSMETIC 1 (dj1-20). dj1-17, dj1-18, dj1-19 rise from COSMETIC to MINOR: spec r2 P5, P7 and beat 9 make them FAIL lines.

How I read it: 4 fps over the whole take (19 sheets of 36 frames), the mean grey step of every frame pair (320x180) for pops and still stretches, then every frame (30 fps) at each step above 6, each cut, drag, tile-in, morph, fade, burn and caption, and full-size frames of every look.

Spec r2 lines: P1 FAIL (dj2-1), P2 FAIL (dj2-2, dj2-13), P3 FAIL (dj1-2, dj1-3, dj2-3, dj2-4, dj1-7, dj1-14), P4 FAIL (do-4), P5 FAIL (do-6, dj1-17, dj2-10..12), P6 FAIL (dj2-6, dj2-14), P7 FAIL (dj1-18). Beat 1 FAIL (dj2-7, dj1-12), beat 2 FAIL (card not in mc: dj2-1), beat 3 FAIL (dj2-2, do-1, do-2, dj1-2, dj1-3), beat 4 FAIL (dj2-4, dj2-5, dj1-4..7), beat 5 FAIL (do-3, do-5, dj1-8, dj2-10..12), beat 6 FAIL (dj1-11; the crossfade itself PASS), beat 7 PASS (curved cylinder, blur fades in over about 0.5 s, 121.3-121.8), beat 8 PASS on time (each fact 3.2-4 s, last 3.2 s; text dj2-15), beat 9 FAIL (dj2-16, dj1-19).

Fix groups (each one sonnet lane; order MAJOR first):
- **A. chora-construct pull-out and float (MAJOR):** dj1-2, do-1, do-2 (beat 3, 25.8-30.8 s).
- **B. chora-construct fly-out, drag-in, vanish (MAJOR):** dj1-3 (dm-2), do-3, dj2-3.
- **C. demo/ playbook story and transitions (MAJOR):** dj2-1 (no dissolve between looks: fly out/in), dj2-2 (beat 3 of spec r2: mc as a live view, voice spawns), then dj2-6, dj2-7, dj2-9, dj2-14.
- **D. chora-tiling windows and editor (MAJOR):** dj2-4, dj1-4, dj2-5, then dj1-5, dj1-6, dj1-7, dj2-15 (terminal), dj2-17.
- **E. shell overlays in the xp costume (MAJOR):** do-4 (card, LISTENING pill, toast), then dj1-11, dj1-13, dj1-14, dj1-18, dj2-18.
- **F. chora-xp helper and authenticity:** do-5 (MAJOR, paperclip), then do-6, dj1-17, dj2-10, dj2-11, dj2-12, dj2-13.
- **G. take clock and mc page:** dj1-8 (xp tray, tiling bar date, construct and mc clock frozen at 07:42), dj1-12, dj2-8.
- **H. construct scene beats 7-9:** dj1-16, dj2-15 (fact panes), dj2-16, dj1-19, dj1-20, dj2-19.

### Findings per beat

| id | beat | time (s, frame) | severity | element | one line | frame file |
|---|---|---|---|---|---|---|
| dj2-7 | 1 | 0.00 (f0) to 4.5 | MINOR | mc first frame | The first frame shows "No briefing yet." over a 180 px empty block; the brief and the lead task come only at 1.5-5 s (spec beat 1: first frame the settled page with the brief). | b1-first-frame-no-brief-overnight-f0-f225.jpg |
| dj1-12 | 1, 6 | 0.0 (f0), 7.5 (f225), 113.0 (f3390) | MINOR | mc "Overnight" | **reopened**: the heading is still cut in half by the Mail block, light and dark. | b1-b6-overnight-clipped-f225-f3390.jpg |
| dj2-8 | 1, 6 | 9.5 (f285), 113.0 (f3390) | MINOR | mc side column | The helper row shows the raw prompt ("... call the method screencast.start of the client mc and tell me the file ..."); at 113 s the task card still reads "Recording the screen · Stop" though "Screencast saved" showed at 19 s (stale state). | b6-mc-dark-stale-card-prompt-f3390.jpg |
| dj2-1 | 2, 4, 6 | 10.83-11.30 (f325-f339); 37.4-38.3 (f1122-f1150); 69.7-70.3 (f2092-f2103); 109.4, 112.4, 115.4 (f3283, f3372, f3463) | MAJOR | transitions between looks | Seven cross-dissolves with double exposure between looks (mc->xp, construct->tiling, tiling->construct, construct->tiling->mc->cube in beat 6); P1 forbids any dissolve, beats 3-4 want fly out and fly in. The beat 2 question is asked on the xp desktop, not in mc. Reopens dm-6, dm-22 under spec r2. | b2-dissolve-mc-to-xp-f325-f339.jpg, b4-dissolve-construct-to-tiling-f1125-f1150.jpg, b4-dissolve-tiling-to-construct-f2092-f2103.jpg, b6-dissolves-construct-tiling-mc-cube-f3287-f3372-f3463.jpg |
| do-4 | 2, 3, 5 | 12.0 (f360), 19.5 (f585), 80.5 (f2415) | MAJOR | overlays on xp | open: the question card, the "QUESTION FOR YOU" and "LISTENING" pills are construct glass and the "Screencast saved" toast a modern card on the xp desktop (P4). | b2-card-glass-method-clock-pager-f360.jpg, b2-toast-clock-f585.jpg |
| dj1-13 | 2 | 11.3-16.8 (f339-f505) | MINOR | card text | **reopened**: "Coder wants to run Record the screen (screencast.start of mc). Allow?" and the box repeat the method name. | b2-card-glass-method-clock-pager-f360.jpg |
| dj1-8 | 2-6 | 12.0 (f360), 44.0 (f1320), 80.5 (f2415), 123.0 (f3690) | MINOR | clocks | **reopened**: mc and the construct bar read 07:42 for the whole take (frozen), the xp tray 8:41-8:53 AM, the tiling bar "Mon 07 Dec 08:46-08:54" (wrong day: mc says Sunday 6 December); the saved file is 07-42. | b2-toast-clock-f585.jpg, b4-wobbly-then-yaml-f1320-f1429-f1430.jpg |
| dj1-14 | 2, 9 | 16.83 (f505), 148.70 (f4460->f4461) | MINOR | card close | **reopened**: the question card vanishes in one frame in beat 2 and beat 9 (no 160 ms fade out). | b9-card-closes-one-frame-f4460-f4461.jpg |
| dj2-6 | 2-9 | 13.2-16.6, 20.7-23.8, 27.8-30.8, 31.8-34.9, 44.4-47.6, 79.5-83.9, 87.2-90.3, 93.9-99.8, 143.8-146.6 | MINOR | dead time (P6) | Nine stretches of 3-5.9 s where only the pointer, a caption or one typed line moves (P6: none over 2 s); longest 93.9-99.8 on a blank white Notepad. | b5-notepad-f2790-f3045.jpg |
| dj2-9 | 2-7 | 20.5 (Fly out over xp), 103.1 (f3094), 118.0 (f3540) | MINOR | captions | The next beat's caption shows over the old look: "Fly out" for 6 s on the xp desktop before anything flies, "One setting" and "Programmable scene" over the xp desktop before the fly out. | b5-b6-flyout-snaps-f3095-f3096-f3541-f3542.jpg |
| dj2-2 | 3 | 11-36 s, 70-79 s, 103-106 s | MAJOR | story of beat 3 (spec r2) | mc never becomes a live view in the space and nothing is spawned by voice (no xp view, cube, foot or browser pane made by speaking); the take dissolves from mc to a ready xp desktop and every return to construct shows the same prebuilt 4-face cube. Seen in beat 3 and again at the construct entries of beats 5 and 6. | b3-flyout-snap-f925-f926.jpg |
| dj1-2 | 3 | 25.80 (f773->f774), 25.90 (f776->f777) | MAJOR | pull-out (do-1) | open: the dragged sunset window snaps in one frame to a frameless tilted pane, larger, with a flat bright-blue block and a ghost outline behind it; three frames later it grows again by about 1.4x and the chora window under it goes blank. | b3-pull-snap-f773-f774-f777.jpg |
| do-2 | 3 | 25.9-30.8 (f777-f925) | MAJOR | float while xp in use | open: the pulled pane floats tilted for 5 s in front of the full-screen xp desktop with its taskbar (xp in use). | b3-float-over-xp-in-use-f830-f900.jpg |
| dj1-3 | 3, 5, 6 | 30.87 (f925->f926), 103.20 (f3095->f3096), 118.07 (f3541->f3542); also 76.10 | MAJOR | fly out (dm-2) | open: the first frame of every fly out drops the full screen to about 75 % in one frame (mean step 48-70); at 30.87 the floating pane shrinks from about 600 px to 70 px in the same frame. | b3-flyout-snap-f925-f926.jpg, b5-b6-flyout-snaps-f3095-f3096-f3541-f3542.jpg |
| dj2-3 | 3->4, 5 | 36.63 (f1098->f1099); 74.5-75.2 (f2236-f2256) | MAJOR | a window vanishes (P3) | On "open a tiling desktop" the Sunset pane vanishes in one frame and reappears only at 44 s as a tile; on the drag in the pane is lost after it slides behind the cube edge and the face stays empty for 0.7 s until the step in. | b3-pane-vanish-f1098-f1099.jpg, b5-dragin-behind-cube-empty-face-f2232-f2244-f2260.jpg |
| dj2-4 | 4 | 40.43 (f1212->f1213), 43.83 (f1314->f1316), 44.03-44.13 (f1321-f1324) | MAJOR | tile-in flash | The first tile-in fills the right half with flat lavender for one frame; the third paints the lower half lavender and grey for one frame, the terminal jumps to large stretched type, then the top-right tile is a blank light box for 4 frames. Reopens dm-23 (and dj1-5 below). | b4-tilein-flash-f1212-f1213-f1214.jpg, b4-tilein-pop-f1314-f1315-f1316-f1321.jpg |
| dj1-5 | 4 | 40.43, 43.83 | MINOR | tile-in | **reopened**: windows still arrive at full tile size in one frame, no growth from the slot. | b4-tilein-flash-f1212-f1213-f1214.jpg |
| dj1-6 | 4 | 44.0-47.6 (f1320-f1429), 47.67 (f1430) | MINOR | editor | open: wobbly.rs in small type for 3.6 s, then a one-frame snap to chora-tiling.yaml. | b4-wobbly-then-yaml-f1320-f1429-f1430.jpg |
| dj2-5 | 4, 6 | 49-69.7 (f1560, f1830, f2025); 110.5 (f3315) | MAJOR | editor text clipped | The yaml lines run past the tile edge; from 57.7 s the view scrolls sideways so the colour edit reads "nt_2: '#ec4899', line: '#64748b"; the title bar is cut in half at the tile top and the save line reads "hora-tiling.yaml" 200L written"; the same clipped view in dark mode. The live edit, the point of beat 4, cannot be read. | b4-editor-clipped-f1560-f1830.jpg, b4-b6-grey-tile-f2025-f3315.jpg |
| dj2-15 | 4, 8 | 52.0 (f1560), 131.0 (f3930) | MINOR | stretched text | The tiled terminal shows tall condensed glyphs (buffer scaled to the box); the fact panes on the cylinder show squeezed type. | b4-editor-clipped-f1560-f1830.jpg, b8-fact-text-squeezed-f3930.jpg |
| dj1-7 | 4 | 63.53 (f1906->f1907) | MINOR | reload | open: on save all three tile contents jump in one frame (editor reflow, chora page rescaled small, sunset zooms out); only the gaps fade. | b4-reload-jump-f1906-f1907.jpg |
| dj1-4 | 4, 6 | 66.73 (f2002) to 69.7; 110.5 (f3315) | MAJOR | grey tile | **reopened**: on "back to construct" the sunset tile vanishes and the right column becomes one tile whose lower 55 % is flat grey (dark void in beat 6), the chora page in it at about 6 px type. | b4-b6-grey-tile-f2025-f3315.jpg |
| dj2-17 | 4, 6 | 40-70, 108-112 | COSMETIC | tiling bar | The bar reads "Looks: xp, mc, construct" next to Apps: a debug-like label in the rice. | b4-wobbly-then-yaml-f1320-f1429-f1430.jpg |
| do-3 | 5 | 74.40 (f2232) | MAJOR | drag in | open: the held pane slides behind the cube's left edge (clipped by the face) while the pointer holds it over the face. | b5-dragin-behind-cube-empty-face-f2232-f2244-f2260.jpg |
| dj2-14 | 5 | 75.2-79.3 (f2256-f2380), 77.1 (f2313->f2317) | MINOR | beat 5 entry | The person steps into XP 1, steps out after 0.9 s, the cube whips 90 degrees in 4 frames to XP 2 and steps in again; the dragged window is never used in xp. | b5-stepout-whip-turn-f2290-f2313-f2314-f2317.jpg |
| do-5 | 5 | 79.3-103 (f2380-f3095) | MAJOR | paperclip helper | open: no paperclip greets on entry and none is clicked in the whole xp beat (only a clip icon in the tray). | b5-xp-no-helper-pager-fakeload-f2415.jpg |
| dj2-11 | 2, 3, 5 | 12.0 (f360), 80.5 (f2415), 101.5 (f3045) | MINOR | xp taskbar | A "1 2 3 4" workspace pager stands in the xp taskbar; XP has none (P5). | b5-xp-no-helper-pager-fakeload-f2415.jpg |
| dj2-13 | 5 | 79-103 (f2415) | MINOR | fake app (P2) | The "load — per core, last minute" window names its cores red, orange, yellow, green ... : a scripted stand-in, not a real app. | b5-xp-no-helper-pager-fakeload-f2415.jpg |
| do-6 | 5 | 84-90 (f2550) | MINOR | Start menu | open: "Lock" beside Log Off and Turn Off Computer. | b5-start-menu-f2550.jpg |
| dj1-17 | 5 | 84-90 (f2550) | MINOR | Start menu | **reopened** (raised, P5): "Foot" and "Foot Client" in the left column. | b5-start-menu-f2550.jpg |
| dj2-10 | 5 | 84-90 (f2550, f2655) | MINOR | Start menu, Control Panel | Right column has "Screenshot" and lacks My Recent Documents, Search, Printers and Faxes; pinned "Terminal / Type commands" and "Chat with a helper"; Control Panel is a cascade of invented items (Desktop ▸, Effects ▸, Sound ▸, no XP applet names) and its window never opens. | b5-start-menu-f2550.jpg, b5-control-panel-cascade-f2655.jpg |
| dj2-12 | 5 | 91.3-103 (f2790, f3045) | MINOR | Notepad | No menu bar (File Edit Format View Help), title "Notepad" not "Untitled - Notepad", a block caret; white and empty for 3 s, one line typed in 10 s. | b5-notepad-f2790-f3045.jpg |
| dj1-11 | 6 | 106.63 (f3199->f3200) | MINOR | HUD pills (dm-27) | **reopened**: the LISTENING pill and the top bar go dark in one frame while the space starts its 0.6 s fade. | b6-pill-snap-f3199-f3200.jpg |
| dj2-19 | 5-8 | 103-106 (f3150), 123 (f3690), 131 (f3930) | COSMETIC | construct scene | The light space is a flat white void behind the cube; windows stand off the cylinder as flat planes past its rim. | b7-cylinder-f3690.jpg |
| dj1-16 | 8 | 137.40 (f4121->f4122), 140.67 (f4219->f4220) | MINOR | blurred background | **reopened**: a purple blurred block pops into the background in one frame and out again in one frame. | b8-blob-in-out-f4121-f4122-f4219-f4220.jpg |
| dj1-20 | 8->9 | 140.6-141.3 (f4216-f4233) | COSMETIC | ring turn | open: the cylinder whips about three faces back in 0.6 s as it turns back into the cube. | b8-blob-in-out-f4121-f4122-f4219-f4220.jpg |
| dj1-18 | 9 | 142.8-148.7 (f4365) | MINOR | helper name (P7) | **reopened** (raised): "Question from Atlas" in beat 9, "Question from Coder" in beat 2. | b9-atlas-card-f4365.jpg |
| dj2-18 | 2, 9 | 12.0 (f360), 145.5 (f4365) | COSMETIC | card text | The card says "A spoken 'yes' does not count." while the spec story has the person say yes; the burn card says panes are "hidden until you restore it", the caption says burned to ashes. | b9-atlas-card-f4365.jpg |
| dj2-16 | 9 | 155.5-157.5 (f4665->f4722) | MINOR | burn end, ashes | The burn does not reach 100 %: unburnt strips still glow while the whole cube dims out; no ash drifts, settles or stays visible (dm-17 remainder). | b9-burn-f4575-f4665.jpg, b9-no-ash-bar-pointer-closing-f4722-f4752.jpg |
| dj1-19 | 9 | 157.4-158.5 (f4722-f4752) | MINOR | closing | **reopened** (raised, spec beat 9): the top bar and the pointer are on screen under the closing line as it fades in. | b9-no-ash-bar-pointer-closing-f4722-f4752.jpg |

Per beat, what holds: beat 1 date line, weather, agenda, mail, voice lines as captions, reaction at 1.5-5 s; beat 2 Start pressed in mc (9.5 s), card fades in, toast path "~/Videos/Screencasts/2026-12-06_07-42-00.mp4"; beat 3 the xp drag across the desktop at constant size (24.2-25.8, every frame); beat 4 three tiles with gaps, gaps and borders fade over about 15 frames after the reload, new accent colours; beat 5 no construct HUD on xp, Luna frame, tray tooltip "Volume 40%"; beat 6 construct, tiling and mc dark, xp keeps Luna, background fade 0.6 s; beat 7 continuous morph and curved band (every frame distinct 121.0-123.4); beat 8 three facts 3.2-4 s each; beat 9 the burn from the edges with a warm glow over every face, card answered by its Yes button, fade to black.

### dm and earlier rows on this take

| row | state before | on this take | frame |
|---|---|---|---|
| dm-1 | closed | closed: no cube overlay, face strip or key hints on xp (79-103 s); the glass pills there are do-4. | b5-xp-no-helper-pager-fakeload-f2415.jpg |
| dm-2 | fix landed, not judged | **open** as dj1-3 (three fly outs). | b5-b6-flyout-snaps-f3095-f3096-f3541-f3542.jpg |
| dm-3 | closed | closed: burn in construct over every face, warm edges. | b9-burn-f4575-f4665.jpg |
| dm-5 | partly | closed for beat 1 (it moves 0-7.5 s); the dead time left is dj2-6. | b1-first-frame-no-brief-overnight-f0-f225.jpg |
| dm-6 | fix landed, not judged | **reopened** as dj2-1: the cut is a dissolve now, and spec r2 P1 forbids that too. | b2-dissolve-mc-to-xp-f325-f339.jpg |
| dm-7 | closed, not judged | closed: no temp path. | b2-toast-clock-f585.jpg |
| dm-8 | partly | partly: 3.1 s still after the yes (20.7-23.8); in dj2-6. | - |
| dm-9 | fix landed, not judged | **open** as dj1-2. | b3-pull-snap-f773-f774-f777.jpg |
| dm-10 | fix landed, not judged | closed: three tiles with gaps (44-69 s). | b4-editor-clipped-f1560-f1830.jpg |
| dm-11 | fix landed, not judged | closed: no cube flash before "back to construct"; that moment has dj1-4 and dj2-1. | - |
| dm-12 | fix landed, not judged | closed for the looks (0.6 s fade, xp Luna); pills are dj1-11. | b6-pill-snap-f3199-f3200.jpg |
| dm-13 | fix landed, gate red | closed: continuous morph 121.0-123.4. | b7-cylinder-f3690.jpg |
| dm-14 | closed (edge) | closed: curved band, blurred wallpaper. | b7-cylinder-f3690.jpg |
| dm-15 | not closed | closed: no still stretch over 2 s in 119-143. | - |
| dm-16 | closed (text) | closed: three facts turn in, readable 3.2-4 s each; squeezed type is dj2-15. | b8-fact-text-squeezed-f3930.jpg |
| dm-17 | not judged | partly: closing line and fade to black hold; burn end and ashes are dj2-16. | b9-no-ash-bar-pointer-closing-f4722-f4752.jpg |
| dm-18 | closed, not judged | closed: no one-frame vanish; the end is a 1 s dim (dj2-16). | b9-burn-f4575-f4665.jpg |
| dm-19 | fixed | closed. | - |
| dm-20 | closed | closed (path and date of the file); the clock contradiction is dj1-8. | b2-toast-clock-f585.jpg |
| dm-21 | open | **open** as dj1-2. | b3-pull-snap-f773-f774-f777.jpg |
| dm-22 | closed | **reopened** as dj2-1 (dissolves). | b4-dissolve-construct-to-tiling-f1125-f1150.jpg |
| dm-23 | closed | **reopened** as dj2-4 and dj1-5. | b4-tilein-flash-f1212-f1213-f1214.jpg |
| dm-24 | open, half done | open as dj1-6, dj1-7, and dj2-5 (edit unreadable). | b4-editor-clipped-f1560-f1830.jpg |
| dm-25 | closed | closed: answered by the Yes button (148.7); closes in one frame: dj1-14. | b9-card-closes-one-frame-f4460-f4461.jpg |
| dm-26 | closed | closed: no vanish. | b9-burn-f4575-f4665.jpg |
| dm-27 | open, half done | open as dj1-11. | b6-pill-snap-f3199-f3200.jpg |
| dj1-1 | closed 5cae9f34e | closed: opens on "Good morning", no end state; the empty brief is dj2-7. | b1-first-frame-no-brief-overnight-f0-f225.jpg |
| dj1-4, dj1-5, dj1-8, dj1-11..14, dj1-16..19 | closed or fix landed | **reopened** with the frames in the table above. | - |
| dj1-2, dj1-3, dj1-6, dj1-7, dj1-20 | open | open (table above). | - |
| dj1-9 | closed | closed: beat 1 moves throughout. | - |
| dj1-10 | closed | closed: closing line 0.8 s after the last visible ember; ashes are dj2-16. | - |
| dj1-15 | closed | closed: Start is pressed on the mc card (9.5 s); the move to xp is dj2-1. | - |
| do-1..do-6 | open | all open (do-1 = dj1-2 frames; do-2, do-3, do-4, do-5, do-6 in the table). | - |

Compared with "## r1" (read after my pass): r1 accepted the dissolves (dm-6, dm-22) under the old playbook; spec r2 P1 now fails them. Rows r1 or the fix lanes closed but seen again here: dj1-4, dj1-5, dj1-8, dj1-11, dj1-12, dj1-13, dj1-14, dj1-16, dj1-17, dj1-18, dj1-19. New since r1: the flat-colour flashes of the tile-in, the clipped and sideways-scrolled editor, the pane that vanishes on "open a tiling desktop", the missing r2 beat 3 story, and the xp authenticity rows of spec P5 (pager, Start menu column, Control Panel, Notepad).

## r3a

Judge: demo-judge-r3a (opus, blind to r3b). Take r1: dev d7b66231, run 3 (9 PASS), artifact 2Xb3nUqoLxyHnSDGuYzy1Y, 195.4 s, 5861 frames at 30 fps.
Method: 1 fps sheets, 4 fps frames, a per-frame diff of all 5861 frames (isolated spikes, static stretches), 30 fps strips around every cut, drag, tile-in, morph, fade, burn and card. Frames: media/demo-judge-r3a/ (26 files, f = frame at 30 fps).

**Verdict: FIX.** 0 BLOCK, 6 MAJOR, 16 MINOR, 3 COSMETIC (new dj3a rows), plus 16 open rows still open on this take (list at the end).

PM glance: P1 partly (foot shows a prompt and one command, but in 7 px type; 104.5-109.8 s nothing but the balloon: dj3a-17); P2 confirmed (dj3a-1); P3 confirmed (dj3a-5); P4 rejected as a jump (eased wheel scroll f78-f115 and back f159-f186), but the lead and body vanish in one frame f187 (dj3a-7); P5 confirmed, two dark frames f4696-f4697 (dj3a-21).

### Fix groups (one sonnet lane each)
1. burn (plugins/effects, playbook beat 9): dj3a-1, dj2-16, dj1-19.
2. construct drag and spawn (pull, place, spawn): dj3a-3, dj3a-11.
3. construct flights (camera, open_view/cube.open): dj3a-4, dj3a-5, dj3a-19.
4. tiling tile-in and editor: dj3a-6 (dm-23, dj2-15), dj1-6.
5. dark-mode transition and HUD costume (shared theme, voice pill): dj3a-13, dj3a-14, dj1-11/dm-27.
6. cylinder scene (blur pass, pane z-order, inactive pane dimming): dj3a-21, dj3a-22, dj3a-10.
7. cards and helper text (assistant, shell cards): dj3a-2, dj3a-9, dj3a-16, dj1-14, dj2-8.
8. xp (chora-xp): dj3a-12, dj2-10.
9. playbook pacing and story (demo/playbook.yaml): dj3a-7 (mc reveal, may be mc), dj3a-8, dj3a-18, dj3a-17, dj3a-15, dj3a-20, dj2-6, dj2-9.

### Beat table (spec line: PASS/FAIL, frame)
| beat | spec lines | findings |
|---|---|---|
| 1 mc morning (0-8.5) | first frame settled with brief PASS f0; top task leads after "Record a chora screencast" PASS f207; side column hides (Super+n) FAIL (never hides, f0-f255); nothing clipped PASS | dj3a-7 lead/body vanish f187; dj3a-8 Super+n; dj3a-23 caption covers the mail the scroll reveals f117 |
| 2 screencast (8.5-19.9) | Start on the task card PASS f270; card asks, Yes click PASS f505; recording shows, toast with ~/Videos path and 12-06 date PASS f570; cards fade >= 150 ms FAIL f496 | dj1-14; dead 10.4-16.5 s (dj3a-18) |
| 3 fly out, live views (19.9-64.6) | mc becomes a live view PASS f600-f700; xp spawned next to mc FAIL (mc pane turns into xp, f740-f798); foot, browser by voice PASS f918, f1030 (pop); windows float standing back PASS f1349-f1355; flat at 1:1 in use PASS f1360-f1630; cube turns by keys inside xp FAIL (turned in construct, f1203-f1264); drag-out at constant size, in front FAIL f1775-f1794 | dj3a-2, -3, -4, -9, -10, -11, -12, -15, -19 |
| 4 tiling (64.6-100) | tiling face comes, flies in FAIL (whip cut f2028, 2 s empty f2040-f2099); three windows tile in, no pop FAIL f2101, f2261-f2264; editor opens chora-tiling.yaml FAIL (wobbly.rs first, cut f2353); edit and save, gaps and colours animate PASS f2833-f2846; fly out with tiling intact PASS f2923-f2945 | dj3a-5, dj3a-6, dj1-6, dj3a-14 (pill) |
| 5 xp (100-140) | drag in, in front until it lands PASS f3039-f3078 (but swells, dj3a-3); paperclip greets on entry PASS f3105; opens on click, xp costume PASS f3408 (pops in one frame); Start menu authentic FAIL dj2-10 f3790; Notepad PASS f3990; tray volume: tooltip only "Volume 40%" (COSMETIC dj3a-24); tray clock 7:42 AM = take clock PASS | dj3a-16, dj3a-17, dead 133.5-140.2 s |
| 6 dark (140-149) | construct fades 0.8 s PASS f4307-f4330; mc crossfades FAIL (one-frame snap f4304); HUD pills fade with the space FAIL f4308; xp keeps Luna PASS f4402 | dj3a-13, dj1-11 |
| 7 cylinder (149-156.4) | smooth morph PASS f4564-f4593; true curved cylinder PASS f4630; blur fades in PASS | dj3a-22 (panes hidden, labels float), dj3a-25 (7 of 8 faces black) |
| 8 facts (156.4-171.5) | facts readable >= 3 s PASS (holds 2.5 s plus 2 s turns, f4700-f5160); slide slowly PASS (turns 1.5-2 s, no whip) | dj3a-21 black frame f4696 |
| 9 ashes (171.5-195.4) | helper asks, Yes click PASS f5390; every pane burns to 100 % FAIL (only the cube; mc and right panes stay, f5700); ashes visible FAIL (faint specks f5693); closing within 1.5 s PASS f5712; no top bar or pointer over it FAIL f5718; fade to black PASS | dj3a-1, dj2-16, dj1-19, dead 175.1-181.1 s |

P1-P7: P1 FAIL (in-pane dissolve mc->xp f741, dj3a-4); P2 PASS (real foot, chromium, xp classics; foot's state shown in xp f3330); P3 FAIL (dj3a-1..6, -11, -12, -13, -15, -21); P4 FAIL (voice pill in mc and tiling, dj3a-14); P5 FAIL (dj2-10); P6 FAIL (4 stretches > 4 s, about 30 of 2-4 s; dj3a-18, dj2-6); P7 PASS (one name "coder" f360, f3440, f5390; Yes clicked twice).

### New findings
| id | beat | time (frame) | sev | element | one line | frame file | 2nd sighting |
|---|---|---|---|---|---|---|---|
| dj3a-1 | 9 | 183-190 s (f5500-f5718) | MAJOR | effects burn | only the cube burns; the mc pane (left) and the browser and tiling panes (right) stay whole until the fade, against the caption "every pane burns down to ashes" (spec beat 9; dm-3 regressed) | b9-only-cube-burns-f5700.jpg | mc f5700 and right panes f5706, two places |
| dj3a-2 | 3 | 32.7-34.4 s (f981-f1031) | MAJOR | construct card, browser | the browser question card shows the raw command line: /opt/pw-browsers/chromium-1243/chrome-linux64/chrome --no-sandbox --disable-gpu --user-data-dir=/home/user/chora/target/demo-browser file:///home/user/chora/docs/ | b3-browser-card-devpath-f981.jpg | pane label "Index of /home/user/chora/docs/ - Google Chrome for Testing" f2934 and the page itself a raw directory index f1050 |
| dj3a-3 | 3, 5 | 59.1-59.9 s (f1774-f1794); 101.7-101.9 s (f3051-f3057) | MAJOR | construct drag | drag-out: the window doubles for 19 frames (lifted copy without its xp frame plus the original on the face), the original vanishes in one frame f1794, the copy grows about 1.5x; drag-in: the foot pane jumps larger f3051 and swells skewed to half the screen, then shrinks onto the face (not constant size) | b3-dragout-double-f1774-f1782.jpg, b3-dragout-original-gone-f1794.jpg, b5-dragin-swell-f3051-f3055.jpg | drag-in f3051, second place |
| dj3a-4 | 3 | 24.6-26.6 s (f740-f798) | MAJOR | construct cube.open | "Put xp on a cube next to it": a one-frame grey veil over the scene f740, then the mc pane dissolves into an xp desktop ("Starting XP" double exposure f741-f765), the camera flies into it full screen (paperclip greets, a pane label "mc" under the xp desktop f786-f795) and out; mc reappears from behind the cube f798 | b3-mc-dissolves-to-xp-f739-f741.jpg, b3-xp-labelled-mc-f790.jpg | views vanish in one frame in a flight: dj3a-5 f2028 |
| dj3a-5 | 4 | 67.5-70.1 s (f2024-f2101) | MAJOR | construct flight to tiling | the cube whips left and the cube, mc and sunset panes vanish in one frame f2027->f2028 (white space with grey blocks, a black block f2030-f2033), then 2.0 s of an empty lavender tiling desktop f2040-f2099 | b4-whip-cut-f2027-f2028.jpg, b4-empty-lavender-f2070.jpg | dj3a-4 f740 (same class: a flight hides or swaps views in one frame) |
| dj3a-6 | 4 | 70.0 s (f2101); 75.4-75.5 s (f2261-f2264) | MAJOR | tiling tile-in | sunset tile pops in at about 60 % in one frame f2101; the editor appears in one frame inside the chora tile f2261 with the chora text ghosted behind it, then chora's text is stretched tall and condensed and the sunset tile double-exposed (two suns) f2263-f2264 (dm-23, dj2-15 still open) | b4-sunset-pop-f2100-f2101.jpg, b4-tilein-ghost-stretch-f2261-f2263.jpg | f2101 and f2261, two places |
| dj3a-7 | 1 | 6.2 s (f186->f187) | MINOR | mc lead | "Good morning" and the whole body ("3 entries today ... Standup with the team.") vanish in one frame, then type back in over 0.7 s; the scroll back before it steps at 15 fps (f181-f187) | b1-lead-vanish-f186-f187.jpg | |
| dj3a-8 | 1 | 0-8.5 s | MINOR | playbook beat 1 | the mc side column never hides (spec beat 1: Super+n for about 2 s) | b1-first-frame-f0.jpg | |
| dj3a-9 | 3 | 24.1 s (f723-f739), 30.6 s (f917) | MINOR | construct cards | cards show method calls: "Shall I run cube open of the plugin construct: faces 4?" with `construct.cube.open {"faces":4}`, "Shall I start the program foot?" | b3-mc-dissolves-to-xp-f739-f741.jpg | |
| dj3a-10 | 3-9 | 34.3 s on (f1050, f1820) | MINOR | construct pane dimming | inactive panes are washed out to near white: mc and the browser are blank cards in every wide shot from 34 s, so "mc stays live in the space" is not visible | b3-panes-washed-out-f1050.jpg | |
| dj3a-11 | 3 | 30.6 s (f918), 34.33 s (f1030) | MINOR | construct spawn | spawned panes pop in at full size in one frame (foot f918, browser f1030); the mc pane jumps right and shrinks in the same frame to make room | b3-spawn-pop-mc-jump-f1029-f1030.jpg | |
| dj3a-12 | 3 | 50.5-50.8 s (f1516-f1525) | MINOR | xp drag at the screen edge | the sunset window dragged to the right edge vanishes for 9 frames (taskbar still lists it) and comes back at the edge (P3; one sighting, MAJOR on a second) | b3-sunset-vanishes-edge-f1515-f1520.jpg | |
| dj3a-13 | 6 | 143.47 s (f4303->f4304) | MINOR | mc dark | the mc pane turns dark in one frame before the 0.8 s space fade (spec beat 6: crossfade) | b6-mc-dark-snap-f4303-f4304.jpg | |
| dj3a-14 | 1, 4 | f186, f2261 (all of beat 4) | MINOR | voice pill costume | the construct glass "LISTENING" pill shows inside the mc page and under the tiling bar (P4: construct's glass HUD only in construct) | b4-tilein-ghost-stretch-f2261-f2263.jpg | |
| dj3a-15 | 3 | 42 s (f1203-f1264) | MINOR | playbook beat 3 | the cube turns to XP 4 standing back in construct, never by Ctrl+Alt+arrows inside xp (spec beat 3) | | |
| dj3a-16 | 5 | 113.6 s (f3408), 117.3 s (f3518) | MINOR | xp helper | the helper chat opens in one frame and shows the raw prompt ("call the method screencast.start of the client mc"); on close the welcome balloon greets a second time | b5-helper-raw-prompt-f3440.jpg | |
| dj3a-17 | 5 | 103.5-120 s (f3087-f3600) | MINOR | foot in xp | the terminal that crossed the looks shows 7 px type in a 528x390 black window; 104.5-109.8 s nothing moves but the balloon; one echo at 110 s | b5-foot-tiny-type-f3150.jpg | |
| dj3a-18 | 2, 5, 9 | 10.4-16.5, 104.5-109.8, 133.5-140.2, 175.1-181.1 s | MINOR | playbook pacing | four stretches over 4 s where only the pointer creeps (to Yes, to the tray, to Yes) (P6; dj2-6 still has about 30 of 2-4 s) | | |
| dj3a-19 | 3 | 25.5-26.2 s (f765-f783) | MINOR | paperclip greeting | the paperclip greets in a 1.5 s fly-through of xp in beat 3, before anyone steps into xp | b3-xp-labelled-mc-f790.jpg | |
| dj3a-20 | 3 | 33.0-34.4 s | MINOR | browser content | the browser "on the docs" shows a raw file index, not a docs page (empty state) | b3-panes-washed-out-f1050.jpg | |
| dj3a-21 | 8 | 156.53 s (f4696-f4697) | MINOR | cylinder background | the blurred wallpaper drops to black for two frames as the first fact comes, the hidden panes show as dark slabs, then it fades back over 0.4 s (one sighting, MAJOR on a second) | b8-black-bg-frame-f4695-f4696.jpg | |
| dj3a-22 | 7-8 | 150-171 s (f4600-f5160) | MINOR | cylinder pane z-order | the blurred wallpaper hides the mc, browser and tiling panes; only their labels float ("mc", "Inde...", "tiling") | b8-black-bg-frame-f4695-f4696.jpg | |
| dj3a-23 | 1 | 2.5-6 s (f78-f177) | COSMETIC | caption over content | the scroll reveals "Mail, 3 new" but the "Morning brief" caption covers the mail lines | b1-caption-covers-mail-f117.jpg | |
| dj3a-24 | 5 | 138-140 s (f4150) | COSMETIC | xp tray volume | hover tooltip "Volume 40%" only (XP says "Volume"); no volume slider is opened | | |
| dj3a-25 | 7-8 | f4630 | COSMETIC | cylinder | 7 of 8 faces are flat black slabs until a fact slides in | | |

### Row checks (findings/demo.md open or not yet judged)
Closed on this take: dm-5 (beat 1 moves: voice lines at 1 s and 5 s, scroll f78-f186), dm-7 (toast ~/Videos/Screencasts/2026-12-06_07-42-00.mp4 f570), dm-8 (yes f505 to fly out f600: 3 s), dm-10 (three tiles with gaps f2380), dm-11 (no flash on the fly out f2923-f2945), dm-13 (morph f4564-f4593), dm-14 (curved, blurred f4630), dm-15 (turns every 4 s f4700-f5160), dm-17 (burn to 100 %, caption, fade f5628-f5730; but see dj3a-1), dm-22 (no dissolve into tiling; the whip is dj3a-5), dm-28 (greets on entry f3105), dj1-3 (fly out f1636-f1656 continuous, drag after it), dj1-8 (07:42 in mc, construct, tiling; 7:42 AM tray f186, f1050, f2261, f3150), dj1-12 (no Overnight block shown, nothing clipped f0), dj1-13 (beat 2 card has no method name f360), dj1-16 (no blob 136-141 s), dj1-17 (no Foot in the Start menu f3700), dj1-18 (one name, coder), dj1-20 (smooth turns f4786), do-2 (flat in use f1360-f1630), do-3 (in front on drag in f3039-f3078), do-4 (no construct HUD in xp in use; helper in tooltip costume f3440), do-5 (paperclip f3105), do-6 (no Lock f3700), dj2-7 (brief at f0), dj2-11 (no pager f3700), dj2-12 (Untitled - Notepad, menu bar f3990), dj2-14 (foot dragged in, used f3330), dj2-20, dj2-21 (live: browser placed beside mc, panes kept on step-in f1030, f1360).
Still open: dm-2, dm-9, dm-21, dj1-2, do-1 (dj3a-3 f1775-f1794); dm-4 (umbrella); dm-6, dj2-1 (in-pane dissolve f741, dj3a-4); dm-12 partly (mc snap dj3a-13; tiling dark not legible); dm-16 partly (whip and type fixed; facts are still faces of the ring, not panes over it); dm-23, dj2-15 (f2261-f2264, dj3a-6); dm-24, dj1-6 (wobbly.rs first, cut to the yaml f2353); dm-27, dj1-11 (pill snaps f4307->f4308); dj1-14 (card vanishes f496 in 2 frames, browser card in f981 and out f1030-f1031); dj1-19 (top bar and pointer under the closing line f5712-f5718); dj2-2 partly (dj3a-4); dj2-3 (sunset vanishes f1516-f1525, views vanish f2028); dj2-6 (dj3a-18); dj2-8 (raw prompt in the xp helper f3440); dj2-9 ("Pixel-perfect xp" over construct f3009, "One setting" over xp f4200, "Programmable scene" over xp f4482); dj2-10 (Control Panel cascade with Desktop/Effects submenus, no My Recent Documents or Printers and Faxes, Search without icon, pinned Terminal and Chat f3790); dj2-16 partly (cube to 100 %, ash barely visible f5693); dj2-18 ("A spoken yes does not count." f360); dj2-19 (light space unchanged).
Not judged (not in a take): di-1, di-2, di-3, dj2-13 (the chora window now shows "frames, ms, last minute"; a real graph or a stand-in cannot be told from frames).
dm-flake-blend: the checker's window 34.33-34.37 s is f1030-f1031, the browser card leaving in two frames with a grey band over its command block (dj1-14, dj3a-2); a real frame, not a flake.
## r3b

Judge: opus, blind to r3a (design/demo-spec.md r3 first, then design/demo-playbook.md, findings/demo.md; "## r1"/"## r2" only after my own pass). Take r1: Artifact 2Xb3nUqoLxyHnSDGuYzy1Y, asset 3c69faf1 (195.4 s, 5861 frames, 1280x720 at 30 fps; dev d7b66231, playbook run 3: 9 PASS). No retake: every BLOCK/MAJOR below has its second sighting inside this take. Frames: media/demo-judge-r3b/ (40 files, frame number in the name and in the picture; frame n = decode index, t = n/30).

How I read it: 2 fps sheets of the whole take (20 sheets), the mean grey step of every frame pair (160x90) for snaps and still stretches, 30 fps strips at every step above 3 and at each cut, drag, tile-in, morph, fade, burn and caption, full-size frames of every look, and pixel measures for the beat 1 scroll (vertical shift per frame) and the beat 4 gap change (edge position per frame).

**Verdict: FIX.** BLOCK 0, MAJOR 4 new (dj3b-1..4) + 3 open rows confirmed (do-1/dm-2, do-3, dj2-1 reopened by dj3b-3), MINOR 17 new + 11 open MINOR rows confirmed (dm-12, dm-13, dm-23 keep MAJOR rows open with these remnants), COSMETIC 3 new. xp-66 (Start menu overlap) not counted; it did not show in this take.

PM glance, frame-checked: P1 REJECTED as stated, CONFIRMED in kind: the foot window in xp is not empty (prompt, `echo good morning from xp`, its output, f3240 at 108 s), but its type is about 9 px in two lines of a 560x530 black window, so at viewing size it reads as an empty black box, and 103.5-107.0 and 110.0-113.5 s nothing else moves (dj3b-12). P2 CONFIRMED: only the xp cube burns; mc and tiling panes stand unburnt under the closing line (f5712); the browser pane had vanished before (f5253) (dj3b-4). P3 CONFIRMED: 67.43-67.70 s the flight whips through the space past the foot pane (black block) and the browser (white), then 67.7-70.0 s an empty lavender tiling desktop, then the sunset tile pops in at about 60 % size in one frame (f2101) (dj3b-9, dj3b-10). P4 CONFIRMED as a stepped scroll: 16 steps of 15 px at 10 Hz, 2.47-3.97 s (f74-f119), and back 5.2-6.2 s (f156-f186); no easing (dj3b-5). P5 CONFIRMED: f4696 (156.53 s) the blurred wallpaper drops to black for one frame, the three hidden panes reappear as dark slabs, then the blur fades back over 0.3 s (dj3b-17).

Spec r3 lines: P0 FAIL (dj2-9: feature captions come before the look settles), P1 FAIL (dj3b-3 see-through mc to xp), P2 FAIL (dj3b-4, dj3b-12 foot state not visible), P3 FAIL (dj3b-1, dj3b-2, dj3b-3, do-1, do-3, dj3b-9, dj3b-16, dj3b-17, dj1-14, dj1-11), P4 FAIL (dj3b-7 construct HUD over xp at every fly out), P5 FAIL (dj2-10, dj3b-13), P6 FAIL (dj2-6 list below, dj3b-10, dj3b-14, dj3b-15), P7 PASS ("Question from Coder" in beat 2 f330 and beat 9 f5260; paperclip has no name).
Beats: 1 FAIL (dj3b-5 stepped scroll, dj3b-6 side column never hides; first frame settled with brief PASS f0; lead task PASS 6.5 s), 2 FAIL (card in 2 frames dj1-14; saved toast while "Recording the screen" dj2-8; Start on the task card, card, Yes PASS 10.0-16.0 s), 3 FAIL (dj3b-2, dj3b-3, dj3b-8, dj3b-11, do-1; mc live pane, xp cube, foot, browser spawned by voice PASS; no drag-out from xp in use PASS; cube turned by keys in construct, not inside xp: dj3b-21), 4 FAIL (dj3b-9, dj3b-10, dj1-6; three tiles with gaps PASS; gaps 12->32 and border colour animate over 11 frames f2835-f2846 PASS; tiling face intact on fly out PASS f2944), 5 FAIL (do-3, dj3b-12, dj3b-13, dj2-10; paperclip greets on entry f3105 and opens on a click f3405 PASS; Notepad "Untitled - Notepad" with menu bar PASS; tray clock 7:42 AM = take clock PASS), 6 FAIL (dj3b-15, dj3b-16, dj1-11; space crossfade 143.4-144.1 s PASS; xp keeps Luna PASS), 7 FAIL (dj3b-1, dj3b-17, dj3b-18; blur fades in 152.4-153.0 s PASS), 8 FAIL (dj2-15 squeezed type, dj3b-19 whips; each fact >= 3 s PASS: One scene 157.0-160.0, Voice 161.0-164.4, Windows 164.8-168.3, Looks 169.0-172.3), 9 FAIL (dj3b-4, dj2-16 no ash; helper asks, Yes click PASS f5430; cube burns from its edges to 100 % PASS 183-189.5; closing line 190.47 s within 1.5 s, no top bar or pointer over it PASS; fade to black PASS).

### Fix groups (each one sonnet lane; MAJOR first)
- **A. chora-construct pane lifecycle and layout (MAJOR):** dj3b-1 (panes vanish in one frame f4603, f5253), dj3b-2 (pane row re-lays in one frame on spawn and drop, f1031, f1229), then dj3b-8 (washed-out unfocused panes), dj3b-16 (label pills stay light in dark).
- **B. chora-construct face handover, drag out and in (MAJOR):** do-1/dm-2 (pull doubles the window f1775-f1790, lifted copy smaller and frameless), do-3 (drag-in pane behind the face f3067-f3080, then snaps in front f3081), dj3b-11 (pane balloons and shears past the screen edge f3051-f3060).
- **C. effects burn plugin (MAJOR):** dj3b-4 (every pane of the space burns, not only the cube), dj2-16 (ashes settle and stay).
- **D. demo/ playbook story and pace (MAJOR for dj3b-3):** dj3b-3 ("Put xp on a cube" dives into xp through a see-through blend, f740-f746), dj3b-14 (second dive into xp after dark mode), dj3b-5 (eased scroll), dj3b-6 (Super+n side column), dj3b-12 (foot type size, typing pace), dj2-6, dj2-9, dj2-14, dj3b-21.
- **E. construct camera and cylinder (beats 4, 7, 8):** dj3b-10 (whip pans through the space on tiling fly in/out), dj3b-17 (one black frame), dj3b-18 (morph folds a face away), dj3b-19 (fact whips, cylinder undone by a spin), dj2-15, dj2-19.
- **F. chora-tiling tile-in and editor:** dj3b-9 (tiles pop in at part size, stretched snapshot and double image f2262), dj1-6.
- **G. shell overlays and cards:** dj1-14 (card fade < 150 ms), dj1-11 (LISTENING snap), dj3b-15 (mc pane snaps dark), dj3b-7 (construct HUD over xp at fly out), dj3b-20 (raw calls and command lines on question cards), dj2-8, dj2-18.
- **H. chora-xp authenticity:** dj3b-13 (tray volume only a tooltip under the paperclip), dj2-10 (Start menu).

### New findings (also appended to findings/demo.md)
| id | beat | time (s, frame) | sev | element | one line | frame file |
|---|---|---|---|---|---|---|
| dj3b-1 | 7, 9 | 153.43 f4603; 175.10 f5253 | MAJOR | construct scene | panes vanish in one frame (P3): mc, browser and tiling panes go at once as the cylinder is built, their label pills stay as orphans and the camera jumps; again the browser pane at the burn question, never to return (second sighting f5253) | b7-panes-before-f4602, b7-panes-vanish-f4603, b9-browser-vanish-f5253 |
| dj3b-2 | 3 | 34.33-34.37 f1030-f1031; 40.97 f1229 | MAJOR | construct place | spawning or dropping a pane re-lays the whole pane row in one frame: mc jumps right and washes out while the browser pops in at full size; on the drop every pane jumps again (second sighting f1229). Likely what dm-flake-blend saw at 34.33 s | b3-before-relayout-f1029, b3-relayout-snap-f1031, b3-before-relayout2-f1228, b3-relayout-snap2-f1229 |
| dj3b-3 | 3 | 24.67-24.90 f740-f747; 25.0-26.3 | MAJOR | playbook beat 3, construct cube open | "Put xp on a cube": one grey frame over everything (f740), then the xp desktop over the still visible mc pane, a double exposure with a "Starting XP" card (f741-f746), the camera dives into xp 1.6 s and flies out; spec P1 no dissolve (reopens dj2-1); second sighting of a double image: f2262 | b3-grey-flash-f0740, b3-xp-over-mc-double-f0743 |
| dj3b-4 | 9 | 183.0-190.5 f5490-f5715 | MAJOR | effects burn | only the xp cube burns; the mc pane (left) and the tiling pane (right) stand unburnt to the fade and the closing line runs over the mc pane; the caption says "every pane burns" (second sighting: two panes, 225 frames each; the browser pane vanished instead of burning, dj3b-1) | b9-unburnt-panes-f5712 |
| dj3b-5 | 1 | 2.47-3.97 f74-f119; 5.2-6.2 f156-f186 | MINOR | playbook beat 1 / mc scroll | the page scrolls in 16 steps of 15 px at 10 Hz with no easing, then back; reads as the content jumping (PM P4) | b1-stepped-scroll-f0072-f0086 |
| dj3b-6 | 1 | 0-8.5 f0-f255 | MINOR | playbook beat 1 | the mc side column never hides (spec beat 1: Super+n for about 2 s) | b1-stepped-scroll-f0072-f0086 |
| dj3b-7 | 3, 5, 6 | 26.23 f787; 54.50 f1636; 140.0 f4200; 149.0 f4470 | MINOR | construct HUD | before each fly out from xp, the construct top bar and the pane label pills (mc, Foot, Index of ..., tiling) draw over the full-screen xp desktop for 5-10 frames; the paperclip vanishes in one frame (P4) | b3-hud-over-xp-f0787, b3-hud-over-xp2-f1636, b6-hud-over-xp3-f4200 |
| dj3b-8 | 3, 4, 6 | 35-41 f1050; 62-67 f1890; 98-101 f2950 | MINOR | construct pane veil | unfocused panes fade to near white (mc, browser) or flat grey (foot), so the live views read as blank pages; "mc stays live in the space" is not visible | b3-relayout-snap-f1031, b4-whip-pan-out-f2938 |
| dj3b-9 | 4 | 70.03 f2101; 72.37 f2180; 75.37-75.6 f2261-f2268 | MINOR | chora-tiling tile-in | tiles pop in at part size in one frame (sunset at about 60 %, chora at about 30 %); when the editor opens, the chora tile shows a stretched snapshot with doubled text and the sunset tile a double image (f2262) (reopens dj1-5, dj2-4 kind) | b4-sunset-pop-f2101, b4-chora-pop-f2180, b4-stretch-double-f2262 |
| dj3b-10 | 4 | 67.43-70.0 f2023-f2100; 97.6-97.95 f2928-f2943 | MINOR | construct flight | flights into and out of tiling whip across the space in 10-20 frames past the foot (black block) and browser (white) panes, then 2.3 s of an empty lavender desktop before the first tile (PM P3) | b4-whip-pan-f2026, b4-empty-tiling-f2050, b4-whip-pan-out-f2938 |
| dj3b-11 | 5 | 102.0-102.2 f3051-f3060 | MINOR | construct drag in | the dragged foot pane balloons to about 3x and shears into a trapezoid past the left screen edge before it lands (do-3 continues from f3067) | b5-dragin-balloon-f3056 |
| dj3b-12 | 5 | 103.5-113.5 f3105-f3405 | MINOR | playbook beat 5 / foot | the window that crossed looks shows its state in about 9 px type (two lines); nothing else moves 103.5-107.0 and 110.0-113.5 s; the central moment (P2) reads as an empty black window (PM P1). Prompt reads root@vm | b5-foot-tiny-f3240 |
| dj3b-13 | 5 | 136.5-139.9 f4095-f4197 | MINOR | chora-xp tray | the tray volume shows only a "Volume 40%" tooltip, half under the paperclip; XP opens a volume slider on a click (P5) | b5-tray-tooltip-f4140 |
| dj3b-14 | 6 | 146.5-149.0 f4395-f4470 | MINOR | playbook beat 6 | after dark mode the camera flies into xp again for 2.2 s with nothing to do and flies out (P6), the "Programmable scene" caption already over xp | b6-second-xp-dive-f4420 |
| dj3b-15 | 6 | 143.43 f4304 | MINOR | mc theme | the mc pane switches to dark in one frame while the space crossfades over 0.7 s | b6-mc-light-f4303, b6-mc-dark-snap-f4304 |
| dj3b-16 | 6 | 144-152 f4320-f4560 | MINOR | construct label pills | the pane label pills (mc, Index of ..., tiling) stay light grey in the dark space (beat 6: shared parts go dark) | b6-light-pills-f4350 |
| dj3b-17 | 8 | 156.53 f4696 | MINOR | construct scene | one black frame: the blurred wallpaper drops to black, the hidden panes reappear as dark slabs, the blur fades back over 0.3 s (PM P5) | b7-black-frame-f4696 |
| dj3b-18 | 7 | 152.1-152.6 f4560-f4575 | MINOR | construct morph | the cube's side face folds to a sliver and vanishes, then a black body grows behind the still flat xp face; not a smooth cube-to-cylinder morph | b7-morph-fold-f4565 |
| dj3b-19 | 8, 9 | 160.0-160.7 f4800-f4821; 172.3-172.9 f5169-f5187 | MINOR | playbook beats 8-9 / construct | the ring whips past two facts in 0.7 s (they read backwards later); at beat 9 it spins four faces in 0.5 s while turning back into the cube, the cylinder undone without a word (dj1-20 raised) | b8-whip-f4810 |
| dj3b-20 | 3 | 23.9-24.6 f717-f739; 32.5-34.3 f975-f1029 | MINOR | question card text | the cards show raw calls: `construct.cube.open {"faces":4}` and the whole chromium command line (/opt/pw-browsers/chromium-1243/..., --no-sandbox, --user-data-dir=/home/user/chora/target/demo-browser) | b3-raw-call-card-f0720, b3-chromium-cmdline-card-f0980 |
| dj3b-21 | 3 | 42.13-42.4 f1264-f1272 | MINOR | playbook beat 3 | the cube turns by keys only in construct, never inside xp (spec beat 3: Ctrl+Alt+arrows inside xp) | none |
| dj3b-22 | 6 | 145.0 f4350 | COSMETIC | construct hint bar | "Turn right" stands before its keys while every other hint puts keys first | b6-light-pills-f4350 |
| dj3b-23 | 3-9 | 35-175 | COSMETIC | playbook browser | the browser shows a raw "Index of /home/user/chora/docs/" listing titled "Google Chrome for Testing" | b4-whip-pan-out-f2938 |
| dj3b-24 | 2 | 16.5-19.9 f495-f597 | COSMETIC | mc layout | a divider line runs through "Chat with a helper ... Super+A" in the side column | b2-saved-while-recording-f0580 |

### Open rows, checked on this take
- still open: dm-2, do-1, dm-9, dm-21, dj1-2 (pull doubles the window: original stays on the face, lifted copy about 75 % size without its xp frame, f1775-f1790, b3-pull-double-window-f1780); do-3, dj2-3 (drag in: pane behind the front face f3067-f3080, then one-frame snap to an xp window, camera jump, top bar gone f3081; b5-behind-face-f3067, b5-snap-front-f3081); dj2-1, dm-6 (dj3b-3); dm-4 (umbrella); dm-12 (dj3b-15, dj3b-16); dm-13 (dj3b-18); dm-23 (dj3b-9); dm-27, dj1-11 (LISTENING pill dark in one frame f4307-f4308); dj1-6 (editor shows wobbly.rs in tiny type 75.4-78.3 s, then cuts to the yaml, f2262); dj1-14 (card in 2 frames f310-f311, out in 2 f495-f496, card gone in one frame f1030; spec >= 150 ms; b2-card-fadein-f0310, b2-card-gone-f0496); dj1-20 (dj3b-19); dj2-6 (still stretches > 2 s: 10.6-14.1 card, 45.3-49.0 xp, 103.5-107.0, 110.0-113.5, 117.3-120.7, 133.5-140.0 Notepad idle, 175.2-181.0 card); dj2-8 (helper row shows the raw prompt with "screencast.start of the client mc"; "Screencast saved" toast at 18.5 s while the card says "Recording the screen · Stop", f580); dj2-9 ("Pixel-perfect xp" at 100.0 in construct, "One setting" over xp 140.0 f4200, "Programmable scene" over xp 149.0 f4470); dj2-10 (pinned Terminal and Chat with a helper, Control Panel cascade Date and Time/Desktop/Display/Effects/Sound/Taskbar, no Recent Documents or Printers, f3750); dj2-14 partly (beat 5 types in foot; beat 3 still dives into xp and out, dj3b-3); dj2-15 (fact type squeezed at the face edges, "shape"/"scene a" collapse, f4770); dj2-16 (cube burns to 100 %, no ash visible after 189.5 s, f5712); dj2-18 (card "A spoken "yes" does not count." f330); dj2-19 (xp windows stay flat and stick out past the cylinder rim, 155 s); do-4 partly (helper chat in an XP balloon f3405; construct HUD over xp at fly out, dj3b-7).
- closed on this take: dm-5, dj1-9, dm-19 (beat 1 moves from f0); dm-7, dm-20 (toast ~/Videos/Screencasts/2026-12-06_07-42-00.mp4, f580); dm-8 (fly out 4 s after Yes); dm-10, dm-24 (three tiles with gaps, yaml edited, :w "200L written", gaps animate f2835-f2846; except dj1-6); dm-11, dj1-4 (tiling face intact on fly out f2944); dm-14 (curved cylinder, blurred wallpaper f4650); dm-15 (beats 7-8 always moving); dm-17, dm-18, dj1-10 (burn to 100 %, closing line, fade f5714-f5861); dj1-3 (fly outs 26.2, 54.5, 140, 149 s continuous); dj1-8 (07:42 in mc, construct, xp tray 7:42 AM f4140, tiling "Sun 06 Dec 07:42" and "Volume 40%" f2262); dj1-13 (card reads "record the screen"; new raw calls in dj3b-20); dj1-16 (no blob); dj1-18 (Coder in beats 2 and 9); dj1-19 (no top bar or pointer over the closing line, f5714-f5727); do-2 (xp windows flat while in use, 45-54 and 103-140 s); do-5, dm-28 (paperclip greets at beat 5 entry f3105, opens on a click f3405); do-6 (Log Off, Turn Off Computer, no Lock, f3750); dj2-2, dj2-20, dj2-21 live (mc live pane, cube, foot, browser by voice; xp taskbar holds only its own windows; browser beside mc; the snap is dj3b-2); dj2-7 (brief on f0); dj2-11 (no pager in the xp taskbar f4140); dj2-12 ("Untitled - Notepad", menu bar, bar caret f4140); dj2-13 (no "load per core" stand-in).
- not shown on this take: dj1-12 (no Overnight heading in beat 1), dj1-17 (All Programs never opened); di-1 (gate row, not in frames); di-2 and di-3 hold on the take (paperclip greets; the cube stands before the cylinder f4557).
- dm-flake-blend: no blend at 34.33-34.37 s here; the same instant is the one-frame re-layout dj3b-2 (f1030-f1031), most likely what the blend check saw.
