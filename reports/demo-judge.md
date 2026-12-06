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
